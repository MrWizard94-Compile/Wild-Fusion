use serde::Serialize;
use std::env;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
struct ProxyConfig {
    listen_addr: SocketAddr,
    target_addr: SocketAddr,
    one_way_delay_ms: u64,
    jitter_ms: u64,
    loss_pct: f64,
    duration_ms: u64,
    seed: u64,
}

#[derive(Serialize)]
struct ProxySummary {
    mode: String,
    pid: u32,
    listen_addr: String,
    target_addr: String,
    configured_rtt_ms: u64,
    configured_jitter_ms: u64,
    configured_loss_pct: f64,
    c2s_packets: u64,
    s2c_packets: u64,
    c2s_bytes: u64,
    s2c_bytes: u64,
    dropped_packets: u64,
    elapsed_ms: u64,
    c2s_bps: f64,
    s2c_bps: f64,
    total_bps: f64,
}

struct QueuedDatagram {
    deliver_at: Instant,
    to_addr: SocketAddr,
    data: Vec<u8>,
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }

    fn next_f64(&mut self) -> f64 {
        let top = (self.next_u64() >> 11) as f64;
        top / ((1u64 << 53) as f64)
    }

    fn next_range(&mut self, span: u64) -> u64 {
        if span == 0 {
            return 0;
        }
        self.next_u64() % span
    }
}

fn parse_args() -> ProxyConfig {
    let args: Vec<String> = env::args().collect();
    let get = |k: &str| -> Option<String> {
        args.iter().find_map(|a| a.strip_prefix(k).map(|s| s.to_string()))
    };
    let listen_addr: SocketAddr = get("--listen=")
        .unwrap_or_else(|| "127.0.0.1:0".to_string())
        .parse()
        .expect("invalid --listen");
    let target_addr: SocketAddr = get("--target=")
        .expect("--target=<ip:port> required")
        .parse()
        .expect("invalid --target");
    let rtt_ms: u64 = get("--rtt-ms=").and_then(|s| s.parse().ok()).unwrap_or(100);
    let jitter_ms: u64 = get("--jitter-ms=").and_then(|s| s.parse().ok()).unwrap_or(5);
    let loss_pct: f64 = get("--loss-pct=").and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let duration_ms: u64 = get("--duration-ms=").and_then(|s| s.parse().ok()).unwrap_or(8000);
    let seed: u64 = get("--seed=").and_then(|s| s.parse().ok()).unwrap_or(0x5746_4d32);

    ProxyConfig {
        listen_addr,
        target_addr,
        one_way_delay_ms: rtt_ms / 2,
        jitter_ms,
        loss_pct,
        duration_ms,
        seed,
    }
}

fn main() {
    let cfg = parse_args();
    let front_sock = UdpSocket::bind(cfg.listen_addr).expect("bind listen_addr");
    let actual_listen = front_sock.local_addr().expect("local_addr");
    front_sock.set_nonblocking(true).expect("set_nonblocking");

    // Emit READY line immediately so caller knows the bound proxy port
    println!(
        "{{\"event\":\"proxy_ready\",\"pid\":{},\"listen_addr\":\"{}\",\"target_addr\":\"{}\"}}",
        std::process::id(),
        actual_listen,
        cfg.target_addr
    );

    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_stdin = Arc::clone(&stop_flag);
    thread::spawn(move || {
        let mut line = String::new();
        while io::stdin().read_line(&mut line).map(|n| n > 0).unwrap_or(false) {
            if line.trim() == "STOP" {
                stop_stdin.store(true, Ordering::SeqCst);
                break;
            }
            line.clear();
        }
        // EOF on stdin also stops cleanly
        stop_stdin.store(true, Ordering::SeqCst);
    });

    // Map each external client SocketAddr to a dedicated backend UDP socket so replies route to the exact client
    struct ClientPipe {
        client_addr: SocketAddr,
        backend_sock: UdpSocket,
    }

    let mut pipes: Vec<ClientPipe> = Vec::new();
    let mut queue: Vec<QueuedDatagram> = Vec::new();
    let mut rng = Rng(cfg.seed);

    let mut buf = [0u8; 65535];
    let start = Instant::now();
    let mut c2s_packets: u64 = 0;
    let mut s2c_packets: u64 = 0;
    let mut c2s_bytes: u64 = 0;
    let mut s2c_bytes: u64 = 0;
    let mut dropped_packets: u64 = 0;

    let sample_delay = |rng: &mut Rng, base_ms: u64, jitter_ms: u64| -> Duration {
        let offset = if jitter_ms > 0 {
            let span = jitter_ms * 2 + 1;
            rng.next_range(span) as i64 - jitter_ms as i64
        } else {
            0
        };
        let d = (base_ms as i64 + offset).max(0) as u64;
        Duration::from_millis(d)
    };

    loop {
        if stop_flag.load(Ordering::SeqCst) || start.elapsed().as_millis() as u64 >= cfg.duration_ms {
            break;
        }

        // 1. Read datagrams from clients -> schedule toward target_addr
        loop {
            match front_sock.recv_from(&mut buf) {
                Ok((len, src_addr)) => {
                    c2s_packets += 1;
                    c2s_bytes += len as u64;
                    if cfg.loss_pct > 0.0 && (rng.next_f64() * 100.0) < cfg.loss_pct {
                        dropped_packets += 1;
                        continue;
                    }
                    // Ensure pipe socket exists for this client
                    if !pipes.iter().any(|p| p.client_addr == src_addr) {
                        let bsock = UdpSocket::bind("127.0.0.1:0").expect("bind pipe sock");
                        bsock.set_nonblocking(true).expect("pipe nonblocking");
                        bsock.connect(cfg.target_addr).expect("connect target");
                        pipes.push(ClientPipe {
                            client_addr: src_addr,
                            backend_sock: bsock,
                        });
                    }
                    let deliver_at = Instant::now() + sample_delay(&mut rng, cfg.one_way_delay_ms, cfg.jitter_ms);
                    // Encode index or match target via pipe? Schedule direct immediate or delayed send via dedicated queue item tagged by client_addr:
                    // Note: we pass c2s through a tag by setting to_addr = src_addr and handling c2s vs s2c cleanly.
                    queue.push(QueuedDatagram {
                        deliver_at,
                        to_addr: src_addr, // marker: send via pipe matching client_addr if to_addr == client_addr and tag bit? Let's make explicit bool!
                        data: {
                            let mut v = Vec::with_capacity(len + 1);
                            v.push(1u8); // 1 = C2S (send via client's backend_sock to target_addr)
                            v.extend_from_slice(&buf[..len]);
                            v
                        },
                    });
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        // 2. Read datagrams from target server per pipe -> schedule back to client_addr
        for pipe in &pipes {
            loop {
                match pipe.backend_sock.recv(&mut buf) {
                    Ok(len) => {
                        s2c_packets += 1;
                        s2c_bytes += len as u64;
                        if cfg.loss_pct > 0.0 && (rng.next_f64() * 100.0) < cfg.loss_pct {
                            dropped_packets += 1;
                            continue;
                        }
                        let deliver_at = Instant::now() + sample_delay(&mut rng, cfg.one_way_delay_ms, cfg.jitter_ms);
                        queue.push(QueuedDatagram {
                            deliver_at,
                            to_addr: pipe.client_addr,
                            data: {
                                let mut v = Vec::with_capacity(len + 1);
                                v.push(0u8); // 0 = S2C (send via front_sock to pipe.client_addr)
                                v.extend_from_slice(&buf[..len]);
                                v
                            },
                        });
                    }
                    Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }

        // 3. Flush ready datagrams
        let now = Instant::now();
        let mut idx = 0;
        while idx < queue.len() {
            if queue[idx].deliver_at <= now {
                let item = queue.swap_remove(idx);
                let is_c2s = item.data[0] == 1;
                let payload = &item.data[1..];
                if is_c2s {
                    if let Some(pipe) = pipes.iter().find(|p| p.client_addr == item.to_addr) {
                        let _ = pipe.backend_sock.send(payload);
                    }
                } else {
                    let _ = front_sock.send_to(payload, item.to_addr);
                }
            } else {
                idx += 1;
            }
        }

        thread::sleep(Duration::from_millis(1));
    }

    let elapsed_ms = start.elapsed().as_millis().max(1) as u64;
    let secs = (elapsed_ms as f64) / 1000.0;
    let summary = ProxySummary {
        mode: format!("rtt_{}ms_loss_{}pct", cfg.one_way_delay_ms * 2, cfg.loss_pct),
        pid: std::process::id(),
        listen_addr: actual_listen.to_string(),
        target_addr: cfg.target_addr.to_string(),
        configured_rtt_ms: cfg.one_way_delay_ms * 2,
        configured_jitter_ms: cfg.jitter_ms,
        configured_loss_pct: cfg.loss_pct,
        c2s_packets,
        s2c_packets,
        c2s_bytes,
        s2c_bytes,
        dropped_packets,
        elapsed_ms,
        c2s_bps: (c2s_bytes as f64) / secs,
        s2c_bps: (s2c_bytes as f64) / secs,
        total_bps: ((c2s_bytes + s2c_bytes) as f64) / secs,
    };
    println!("{}", serde_json::to_string(&summary).unwrap());
}

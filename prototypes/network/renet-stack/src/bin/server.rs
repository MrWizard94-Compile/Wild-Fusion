use bevy_app::{App, AppExit, FixedUpdate, ScheduleRunnerPlugin, TaskPoolPlugin, Update};
use bevy_ecs::prelude::*;
use bevy_time::TimePlugin;
use core::time::Duration;
use renet::{ConnectionConfig, DefaultChannel, RenetServer};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use std::env;
use std::io::Write;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Instant, SystemTime};
use wf_net_common::{AuthoritativeHost, ServerWireMsg, MAX_DRAIN_PER_TICK, PROTOCOL_ID};

struct NetServerRes {
    server: RenetServer,
    transport: NetcodeServerTransport,
    host: AuthoritativeHost,
    start_instant: Instant,
    last_step: Instant,
    timeout_ms: u64,
    last_telemetry_emit: Instant,
    shutdown_requested_at: Option<Instant>,
    summary_emitted: bool,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn ingest_incoming(mut res: NonSendMut<NetServerRes>) {
    let dt = res.last_step.elapsed();
    res.last_step = Instant::now();

    let NetServerRes {
        ref mut server,
        ref mut transport,
        ref mut host,
        ..
    } = *res;

    server.update(dt);
    let _ = transport.update(dt, server);

    // Drain events to keep queue clean
    while server.get_event().is_some() {}

    // Enqueue all incoming messages across all connected clients immediately
    let cids = server.clients_id();
    for cid in cids {
        while let Some(bytes) = server.receive_message(cid, DefaultChannel::ReliableOrdered) {
            if let Some(rej) = host.enqueue_raw(cid, bytes.to_vec()) {
                if let Ok(out) = serde_json::to_vec(&rej) {
                    server.send_message(cid, DefaultChannel::ReliableOrdered, out);
                }
            }
        }
    }

    transport.send_packets(server);
}

fn drain_and_tick(mut res: NonSendMut<NetServerRes>, mut exit_writer: MessageWriter<AppExit>) {
    let NetServerRes {
        ref mut server,
        ref mut transport,
        ref mut host,
        start_instant,
        timeout_ms,
        ref mut last_telemetry_emit,
        ref mut shutdown_requested_at,
        ref mut summary_emitted,
        ..
    } = *res;

    host.advance_tick();

    // Drain up to MAX_DRAIN_PER_TICK commands per 16ms tick
    for _ in 0..MAX_DRAIN_PER_TICK {
        if let Some((cid, reply)) = host.drain_one() {
            if server.is_connected(cid) {
                if let Ok(out) = serde_json::to_vec(&reply) {
                    server.send_message(cid, DefaultChannel::ReliableOrdered, out);
                }
            }
        } else {
            break;
        }
    }

    // Periodic broadcast ONLY when broadcast_mode == "active"
    if host.broadcast_mode == "active" && last_telemetry_emit.elapsed() >= Duration::from_millis(50)
    {
        *last_telemetry_emit = Instant::now();
        let tick_msg = ServerWireMsg::TelemetryTick {
            tick: host.world.tick,
            revision: host.world.revision,
            mode: "active".to_string(),
            stock_remaining: host.world.ledger.available_of("chest_ore_01", "iron_ore"),
            machine_state: "smelting_active".to_string(),
        };
        if let Ok(out) = serde_json::to_vec(&tick_msg) {
            server.broadcast_message(DefaultChannel::ReliableOrdered, out);
        }
    }

    transport.send_packets(server);

    if host.shutdown_requested && shutdown_requested_at.is_none() {
        *shutdown_requested_at = Some(Instant::now());
    }
    let timed_out = start_instant.elapsed().as_millis() as u64 >= timeout_ms;
    let shutdown_flushed = shutdown_requested_at
        .map(|t| t.elapsed() >= Duration::from_millis(120))
        .unwrap_or(false);

    if (shutdown_flushed || timed_out) && !*summary_emitted {
        *summary_emitted = true;
        transport.disconnect_all(server);
        let summary = host.summary("BEVY", "INDEPENDENT");
        println!("{}", serde_json::to_string(&summary).unwrap());
        let _ = std::io::stdout().flush();
        exit_writer.write(AppExit::Success);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let listen_addr: SocketAddr = parse_arg(&args, "--listen=")
        .unwrap_or_else(|| "127.0.0.1:0".to_string())
        .parse()
        .expect("invalid --listen");
    let timeout_ms: u64 = parse_arg(&args, "--timeout-ms=")
        .and_then(|s| s.parse().ok())
        .unwrap_or(25000);

    let socket = UdpSocket::bind(listen_addr).expect("bind server udp");
    let local_addr = socket.local_addr().expect("local_addr");
    let current_time = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();

    let server_config = ServerConfig {
        current_time,
        max_clients: 64,
        protocol_id: PROTOCOL_ID,
        public_addresses: vec![local_addr],
        authentication: ServerAuthentication::Unsecure,
    };
    let transport = NetcodeServerTransport::new(server_config, socket).expect("netcode server");
    let server = RenetServer::new(ConnectionConfig::default());

    println!(
        "{{\"event\":\"server_ready\",\"listen_addr\":\"{}\",\"pid\":{},\"stack\":\"INDEPENDENT\",\"engine\":\"BEVY\"}}",
        local_addr,
        std::process::id()
    );
    let _ = std::io::stdout().flush();

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.insert_non_send(NetServerRes {
        server,
        transport,
        host: AuthoritativeHost::new(),
        start_instant: Instant::now(),
        last_step: Instant::now(),
        timeout_ms,
        last_telemetry_emit: Instant::now(),
        shutdown_requested_at: None,
        summary_emitted: false,
    });
    app.add_systems(Update, ingest_incoming);
    app.add_systems(FixedUpdate, drain_and_tick);
    app.run();
}

use bevy_app::{App, AppExit, FixedUpdate, ScheduleRunnerPlugin, Startup, TaskPoolPlugin, Update};
use bevy_ecs::prelude::*;
use bevy_time::TimePlugin;
use core::time::Duration;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::env;
use std::io::Write;
use std::net::SocketAddr;
use std::time::Instant;
use wf_lightyear_stack::{register_protocol, M2ReliableChannel, WireFrame};
use wf_net_common::{AuthoritativeHost, ServerWireMsg, MAX_DRAIN_PER_TICK, PRIVATE_KEY, PROTOCOL_ID};

#[derive(Resource)]
struct ServerConfigRes {
    listen_addr: SocketAddr,
}

#[derive(Resource)]
struct ServerState {
    host: AuthoritativeHost,
    start_instant: Instant,
    timeout_ms: u64,
    ready_emitted: bool,
    last_telemetry_emit: Instant,
    shutdown_requested_at: Option<Instant>,
    summary_emitted: bool,
    peer_entities: HashMap<u64, Entity>,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn start_server(mut commands: Commands, cfg: Res<ServerConfigRes>) {
    let mut ncfg = lightyear::prelude::server::NetcodeConfig::default()
        .with_protocol_id(PROTOCOL_ID)
        .with_key(PRIVATE_KEY)
        .with_max_clients(64)
        .with_client_timeout_secs(5);
    ncfg.server_addr_check = false;

    let srv_ent = commands
        .spawn((
            NetcodeServer::new(ncfg),
            LocalAddr(cfg.listen_addr),
            ServerUdpIo::default(),
        ))
        .id();
    commands.trigger(Start { entity: srv_ent });
}

fn emit_ready_once(
    mut state: ResMut<ServerState>,
    q_srv: Query<(&LocalAddr, Option<&Started>), With<NetcodeServer>>,
) {
    if state.ready_emitted {
        return;
    }
    for (local_addr, started) in &q_srv {
        if started.is_some() && local_addr.0.port() != 0 {
            println!(
                "{{\"event\":\"server_ready\",\"listen_addr\":\"{}\",\"pid\":{},\"stack\":\"LIGHTYEAR\",\"engine\":\"BEVY\"}}",
                local_addr.0,
                std::process::id()
            );
            let _ = std::io::stdout().flush();
            state.ready_emitted = true;
            break;
        }
    }
}

/// Runs every frame in Update before MessagePlugin clears MessageReceiver in Last.
fn ingest_incoming(
    mut state: ResMut<ServerState>,
    mut q_clients: Query<
        (
            Entity,
            &mut MessageSender<WireFrame>,
            Option<&mut MessageReceiver<WireFrame>>,
        ),
        (With<ClientOf>, With<Connected>),
    >,
) {
    let mut immediate_rejections: Vec<(Entity, ServerWireMsg)> = Vec::new();
    state.peer_entities.clear();
    for (entity, _sender, recv_opt) in &mut q_clients {
        let peer_key = entity.to_bits();
        state.peer_entities.insert(peer_key, entity);
        if let Some(mut recv) = recv_opt {
            for frame in recv.receive() {
                if let Some(rej) = state.host.enqueue_raw(peer_key, frame.0) {
                    immediate_rejections.push((entity, rej));
                }
            }
        }
    }

    for (entity, rej) in immediate_rejections {
        if let Ok((_e, mut sender, _recv)) = q_clients.get_mut(entity) {
            if let Ok(bytes) = serde_json::to_vec(&rej) {
                let _ = sender.send::<M2ReliableChannel>(WireFrame(bytes));
            }
        }
    }
}

fn drain_and_tick(
    mut state: ResMut<ServerState>,
    mut q_clients: Query<
        (Entity, &mut MessageSender<WireFrame>),
        (With<ClientOf>, With<Connected>),
    >,
    mut exit_writer: MessageWriter<AppExit>,
) {
    state.host.advance_tick();

    // Drain up to MAX_DRAIN_PER_TICK commands per 16ms tick so bursts genuinely exercise queue bounds
    let mut outgoing: Vec<(u64, ServerWireMsg)> = Vec::new();
    for _ in 0..MAX_DRAIN_PER_TICK {
        if let Some(item) = state.host.drain_one() {
            outgoing.push(item);
        } else {
            break;
        }
    }

    for (peer_key, msg) in outgoing {
        if let Some(&entity) = state.peer_entities.get(&peer_key) {
            if let Ok((_e, mut sender)) = q_clients.get_mut(entity) {
                if let Ok(bytes) = serde_json::to_vec(&msg) {
                    let _ = sender.send::<M2ReliableChannel>(WireFrame(bytes));
                }
            }
        }
    }

    // Periodic broadcast ONLY when broadcast_mode == "active" (zero static growth in "idle")
    if state.host.broadcast_mode == "active"
        && state.last_telemetry_emit.elapsed() >= Duration::from_millis(50)
    {
        state.last_telemetry_emit = Instant::now();
        let tick_msg = ServerWireMsg::TelemetryTick {
            tick: state.host.world.tick,
            revision: state.host.world.revision,
            mode: "active".to_string(),
            stock_remaining: state.host.world.ledger.available_of("chest_ore_01", "iron_ore"),
            machine_state: "smelting_active".to_string(),
        };
        if let Ok(bytes) = serde_json::to_vec(&tick_msg) {
            for (_e, mut sender) in &mut q_clients {
                let _ = sender.send::<M2ReliableChannel>(WireFrame(bytes.clone()));
            }
        }
    }

    // Handle shutdown or timeout
    if state.host.shutdown_requested && state.shutdown_requested_at.is_none() {
        state.shutdown_requested_at = Some(Instant::now());
    }
    let timed_out = state.start_instant.elapsed().as_millis() as u64 >= state.timeout_ms;
    let shutdown_flushed = state
        .shutdown_requested_at
        .map(|t| t.elapsed() >= Duration::from_millis(120))
        .unwrap_or(false);

    if (shutdown_flushed || timed_out) && !state.summary_emitted {
        state.summary_emitted = true;
        let summary = state.host.summary("BEVY", "LIGHTYEAR");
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

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.add_plugins(ServerPlugins {
        tick_duration: Duration::from_millis(16),
    });
    register_protocol(&mut app);

    app.insert_resource(ServerConfigRes { listen_addr });
    app.insert_resource(ServerState {
        host: AuthoritativeHost::new(),
        start_instant: Instant::now(),
        timeout_ms,
        ready_emitted: false,
        last_telemetry_emit: Instant::now(),
        shutdown_requested_at: None,
        summary_emitted: false,
        peer_entities: HashMap::new(),
    });

    app.add_systems(Startup, start_server);
    app.add_systems(Update, (emit_ready_once, ingest_incoming));
    app.add_systems(FixedUpdate, drain_and_tick);
    app.run();
}

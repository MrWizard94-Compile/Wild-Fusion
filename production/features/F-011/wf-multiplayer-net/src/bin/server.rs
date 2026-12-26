use bevy_app::{App, AppExit, ScheduleRunnerPlugin, Startup, TaskPoolPlugin, Update};
use bevy_ecs::prelude::*;
use bevy_time::TimePlugin;
use core::time::Duration;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Instant;
use wf_authority_core::identity::AuthSession;
use wf_multiplayer_core::{
    append_unterminated_torn_tail, append_wal_frame, recover_and_repair_world_dir,
    write_verified_snapshot, M6PersistedWorld, M6WalFrame, M6WalPayload, M6_AUTH_SECRET,
};
use wf_multiplayer_net::{
    register_m6_protocol, ClientNetMsg, M6ReliableChannel, M6WireFrame, ServerNetMsg,
    M6_PRIVATE_KEY, M6_PROTOCOL_ID,
};

#[derive(Resource)]
struct ServerCfg {
    listen_addr: SocketAddr,
}

#[derive(Resource)]
struct M6ServerState {
    save_dir: PathBuf,
    crash_boundary: String,
    world: M6PersistedWorld,
    sessions: BTreeMap<String, AuthSession>,
    last_wal_seq: u64,
    last_wal_hash: String,
    recovered_frames: usize,
    recovered_torn_tail: usize,
    actions_accepted: u64,
    idempotent_replays: u64,
    denials: u64,
    start_instant: Instant,
    timeout_ms: u64,
    ready_emitted: bool,
    halted_for_sigkill: bool,
    shutdown_at: Option<Instant>,
    summary_emitted: bool,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn start_server(mut commands: Commands, cfg: Res<ServerCfg>) {
    let mut ncfg = lightyear::prelude::server::NetcodeConfig::default()
        .with_protocol_id(M6_PROTOCOL_ID)
        .with_key(M6_PRIVATE_KEY)
        .with_max_clients(32)
        .with_client_timeout_secs(10);
    ncfg.server_addr_check = false;

    let ent = commands
        .spawn((
            NetcodeServer::new(ncfg),
            LocalAddr(cfg.listen_addr),
            ServerUdpIo::default(),
        ))
        .id();
    commands.trigger(Start { entity: ent });
}

fn emit_ready_once(
    mut state: ResMut<M6ServerState>,
    q_srv: Query<(&LocalAddr, Option<&Started>), With<NetcodeServer>>,
) {
    if state.ready_emitted {
        return;
    }
    for (local_addr, started) in &q_srv {
        if started.is_some() && local_addr.0.port() != 0 {
            let ev = json!({
                "event": "server_ready",
                "listen_addr": local_addr.0.to_string(),
                "pid": std::process::id(),
                "revision": state.world.revision,
                "world_sha256": state.world.world_sha256(),
                "populated_domains": state.world.populated_domain_count(),
                "recovered_frames": state.recovered_frames,
                "recovered_torn_tail": state.recovered_torn_tail,
            });
            println!("{}", ev);
            let _ = std::io::stdout().flush();
            state.ready_emitted = true;
            break;
        }
    }
}

fn handle_clients(
    mut state: ResMut<M6ServerState>,
    mut q_clients: Query<
        (
            &mut MessageSender<M6WireFrame>,
            Option<&mut MessageReceiver<M6WireFrame>>,
        ),
        (With<ClientOf>, With<Connected>),
    >,
    mut exit_writer: MessageWriter<AppExit>,
) {
    if state.halted_for_sigkill {
        if state.start_instant.elapsed().as_millis() as u64 >= state.timeout_ms {
            exit_writer.write(AppExit::Success);
        }
        return;
    }

    for (mut sender, recv_opt) in &mut q_clients {
        let Some(mut recv) = recv_opt else { continue };
        for frame in recv.receive() {
            let Ok(msg) = serde_json::from_slice::<ClientNetMsg>(&frame.0) else {
                continue;
            };
            match msg {
                ClientNetMsg::Auth {
                    player_id,
                    session_id,
                    bump_reconnect,
                    sent_ms,
                } => {
                    if !state.world.players.contains_key(&player_id) {
                        state.denials += 1;
                        let reply = ServerNetMsg::AuthDenied {
                            reason: format!("UNKNOWN_PLAYER:{}", player_id),
                            sent_ms,
                        };
                        if let Ok(b) = serde_json::to_vec(&reply) {
                            let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                        }
                        continue;
                    }
                    if let Some(existing) = state.sessions.get(&session_id) {
                        if existing.player_id != player_id {
                            state.denials += 1;
                            let reply = ServerNetMsg::AuthDenied {
                                reason: format!("SESSION_ID_OWNER_CONFLICT:{}", session_id),
                                sent_ms,
                            };
                            if let Ok(b) = serde_json::to_vec(&reply) {
                                let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                            }
                            continue;
                        }
                    }

                    let epoch = if bump_reconnect {
                        for sess in state.sessions.values_mut() {
                            if sess.player_id == player_id {
                                sess.revoked = true;
                            }
                        }
                        let new_epoch = state
                            .world
                            .advance_player_reconnect_epoch(&player_id)
                            .expect("advance reconnect epoch for validated player");
                        state.last_wal_seq += 1;
                        let wal_path = state.save_dir.join("world.wal");
                        let wf = M6WalFrame::build(
                            state.last_wal_seq,
                            &state.last_wal_hash,
                            M6WalPayload::BumpReconnectEpoch {
                                player_id: player_id.clone(),
                                expected_new_epoch: new_epoch,
                            },
                            state.world.revision,
                        );
                        append_wal_frame(&wal_path, &wf).expect("append BumpReconnectEpoch WAL frame");
                        state.last_wal_hash = wf.frame_hash;
                        new_epoch
                    } else {
                        state.world.players[&player_id].reconnect_epoch
                    };

                    let sess = AuthSession::issue(M6_AUTH_SECRET, &player_id, &session_id, epoch, 1000);
                    let tok = sess.token_mac.clone();
                    state.sessions.insert(session_id.clone(), sess);
                    let reply = ServerNetMsg::AuthAck {
                        player_id,
                        session_id,
                        session_token: tok,
                        reconnect_epoch: epoch,
                        revision: state.world.revision,
                        world_sha256: state.world.world_sha256(),
                        sent_ms,
                    };
                    if let Ok(b) = serde_json::to_vec(&reply) {
                        let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                    }
                }
                ClientNetMsg::SubmitAction { request, sent_ms } => {
                    let wal_path = state.save_dir.join("world.wal");
                    if state.crash_boundary == "pre_commit" && request.request_id == "req-crash-pre" {
                        let _ = append_unterminated_torn_tail(&wal_path);
                        let ev = json!({
                            "event": "ready_for_sigkill",
                            "boundary": "pre_commit",
                            "pid": std::process::id(),
                            "pre_commit_sha256": state.world.world_sha256(),
                        });
                        println!("{}", ev);
                        let _ = std::io::stdout().flush();
                        state.halted_for_sigkill = true;
                        return;
                    }

                    let sessions_clone = state.sessions.clone();
                    let receipt = state.world.apply_action(&sessions_clone, &request);
                    if receipt.replayed_idempotent {
                        state.idempotent_replays += 1;
                    } else if receipt.accepted {
                        state.actions_accepted += 1;
                        state.last_wal_seq += 1;
                        let wf = M6WalFrame::build(
                            state.last_wal_seq,
                            &state.last_wal_hash,
                            M6WalPayload::ClientAction {
                                request: request.clone(),
                            },
                            receipt.revision,
                        );
                        append_wal_frame(&wal_path, &wf).expect("append wal frame");
                        state.last_wal_hash = wf.frame_hash;

                        if state.crash_boundary == "post_commit" && request.request_id == "req-crash-post" {
                            let ev = json!({
                                "event": "ready_for_sigkill",
                                "boundary": "post_commit",
                                "pid": std::process::id(),
                                "committed_sha256": receipt.world_sha256,
                            });
                            println!("{}", ev);
                            let _ = std::io::stdout().flush();
                            state.halted_for_sigkill = true;
                            return;
                        }
                    } else {
                        state.denials += 1;
                    }

                    let reply = ServerNetMsg::ActionAck {
                        receipt,
                        smelter_ingots: state.world.machine_output_qty("smelter.shared.01", "material.iron_ingot"),
                        structures_count: state.world.structures.len(),
                        sent_ms,
                    };
                    if let Ok(b) = serde_json::to_vec(&reply) {
                        let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                    }
                }
                ClientNetMsg::QuerySnapshot { sent_ms } => {
                    let smelter_status = state
                        .world
                        .machines
                        .get("smelter.shared.01")
                        .map(|m| m.status.clone())
                        .unwrap_or_else(|| "absent".to_string());
                    let reply = ServerNetMsg::SnapshotAck {
                        revision: state.world.revision,
                        world_sha256: state.world.world_sha256(),
                        populated_domains: state.world.populated_domain_count(),
                        structures_count: state.world.structures.len(),
                        smelter_status,
                        smelter_ingots: state.world.machine_output_qty("smelter.shared.01", "material.iron_ingot"),
                        alpha_iron_ore: state.world.player_item_qty("player_alpha", "resource.iron_ore"),
                        gamma_wood: state.world.player_item_qty("player_gamma", "resource.wood"),
                        conserved: state.world.verify_item_conservation(),
                        sent_ms,
                    };
                    if let Ok(b) = serde_json::to_vec(&reply) {
                        let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                    }
                }
                ClientNetMsg::RequestShutdown => {
                    if let Ok(b) = serde_json::to_vec(&ServerNetMsg::ShutdownAck) {
                        let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
                    }
                    if state.shutdown_at.is_none() {
                        state.shutdown_at = Some(Instant::now());
                    }
                }
            }
        }
    }

    let timed_out = state.start_instant.elapsed().as_millis() as u64 >= state.timeout_ms;
    let shutdown_ready = state
        .shutdown_at
        .map(|t| t.elapsed() >= Duration::from_millis(120))
        .unwrap_or(false);
    if (shutdown_ready || timed_out) && !state.summary_emitted {
        state.summary_emitted = true;
        // Persist atomic verified snapshot & clear replayed WAL cleanly on graceful shutdown
        let snap_path = state.save_dir.join("world.snap.json");
        let wal_path = state.save_dir.join("world.wal");
        let digest = write_verified_snapshot(&snap_path, &state.world).expect("write clean snapshot");
        let _ = fs::remove_file(&wal_path);
        let summary = json!({
            "event": "server_summary",
            "pid": std::process::id(),
            "revision": state.world.revision,
            "world_sha256": digest,
            "populated_domains": state.world.populated_domain_count(),
            "structures_count": state.world.structures.len(),
            "smelter_ingots": state.world.machine_output_qty("smelter.shared.01", "material.iron_ingot"),
            "gamma_wood": state.world.player_item_qty("player_gamma", "resource.wood"),
            "conserved": state.world.verify_item_conservation(),
            "recovered_frames": state.recovered_frames,
            "recovered_torn_tail": state.recovered_torn_tail,
            "actions_accepted": state.actions_accepted,
            "idempotent_replays": state.idempotent_replays,
            "denials": state.denials,
            "timed_out": timed_out,
        });
        println!("{}", summary);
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
    let save_dir = PathBuf::from(parse_arg(&args, "--save-dir=").expect("--save-dir required"));
    let timeout_ms: u64 = parse_arg(&args, "--timeout-ms=")
        .and_then(|s| s.parse().ok())
        .unwrap_or(30_000);
    let crash_boundary = parse_arg(&args, "--crash-boundary=").unwrap_or_else(|| "none".to_string());

    fs::create_dir_all(&save_dir).expect("create save dir");
    let snap_path = save_dir.join("world.snap.json");
    let (world, last_wal_seq, last_wal_hash, recovered_frames, recovered_torn_tail) = if snap_path.exists() {
        let (w, sum) = recover_and_repair_world_dir(&save_dir).expect("recover and repair world from save dir");
        (w, sum.last_seq, sum.last_frame_hash, sum.frames_replayed, sum.torn_tail_discarded)
    } else {
        let w = M6PersistedWorld::seeded_m6_world(6011);
        let anchor_sha = write_verified_snapshot(&snap_path, &w).expect("write initial snapshot");
        (w, 0, anchor_sha, 0, 0)
    };

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.add_plugins(ServerPlugins {
        tick_duration: Duration::from_millis(16),
    });
    register_m6_protocol(&mut app);

    app.insert_resource(ServerCfg { listen_addr });
    app.insert_resource(M6ServerState {
        save_dir,
        crash_boundary,
        world,
        sessions: BTreeMap::new(),
        last_wal_seq,
        last_wal_hash,
        recovered_frames,
        recovered_torn_tail,
        actions_accepted: 0,
        idempotent_replays: 0,
        denials: 0,
        start_instant: Instant::now(),
        timeout_ms,
        ready_emitted: false,
        halted_for_sigkill: false,
        shutdown_at: None,
        summary_emitted: false,
    });

    app.add_systems(Startup, start_server);
    app.add_systems(Update, (emit_ready_once, handle_clients));
    app.run();
}

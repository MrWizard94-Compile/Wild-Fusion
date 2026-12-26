use bevy_app::{App, AppExit, ScheduleRunnerPlugin, Startup, TaskPoolPlugin, Update};
use bevy_ecs::prelude::*;
use bevy_time::TimePlugin;
use core::time::Duration;
use lightyear::prelude::client::*;
use lightyear::prelude::*;
use serde_json::json;
use std::env;
use std::io::Write;
use std::net::SocketAddr;
use std::time::Instant;
use wf_multiplayer_core::{ClientActionKind, M6ClientRequest};
use wf_multiplayer_net::{
    now_ms, register_m6_protocol, ClientNetMsg, M6ReliableChannel, M6WireFrame, ServerNetMsg,
    M6_PRIVATE_KEY, M6_PROTOCOL_ID,
};

#[derive(Resource)]
struct ClientCfg {
    server_addr: SocketAddr,
    client_id: u64,
}

#[derive(Resource)]
struct ClientRunState {
    script: String,
    player_id: String,
    session_id: String,
    bump_reconnect: bool,
    stale_session_id: Option<String>,
    stale_session_token: Option<String>,
    step: usize,
    waiting_reply: bool,
    session_token: String,
    reconnect_epoch: u64,
    revision: u64,
    world_sha256: String,
    populated_domains: usize,
    structures_count: usize,
    smelter_status: String,
    smelter_ingots: u64,
    gamma_wood: u64,
    conserved: bool,
    initial_reconnect_revision: Option<u64>,
    initial_reconnect_smelter_status: Option<String>,
    initial_reconnect_smelter_ingots: Option<u64>,
    initial_reconnect_world_sha256: Option<String>,
    latencies_ms: Vec<u64>,
    replayed_idempotent_count: u64,
    epoch_mismatch_denied: bool,
    stale_session_denied: bool,
    stale_epoch_denied: bool,
    unauthorized_denied: bool,
    auth_denied: bool,
    auth_denied_reason: Option<String>,
    start_instant: Instant,
    timeout_ms: u64,
    finished: bool,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn start_client(mut commands: Commands, cfg: Res<ClientCfg>) {
    let net_client = NetcodeClient::new(
        Authentication::Manual {
            server_addr: cfg.server_addr,
            client_id: cfg.client_id,
            private_key: M6_PRIVATE_KEY,
            protocol_id: M6_PROTOCOL_ID,
        },
        lightyear::prelude::client::NetcodeConfig::default(),
    )
    .expect("create NetcodeClient");

    let ent = commands
        .spawn((
            net_client,
            LocalAddr("127.0.0.1:0".parse().unwrap()),
            UdpIo::default(),
        ))
        .id();
    commands.trigger(Connect { entity: ent });
}

fn send_msg(sender: &mut MessageSender<M6WireFrame>, msg: &ClientNetMsg) {
    if let Ok(b) = serde_json::to_vec(msg) {
        let _ = sender.send::<M6ReliableChannel>(M6WireFrame(b));
    }
}

fn mk_req(
    s: &ClientRunState,
    req_id: &str,
    epoch_override: Option<u64>,
    action: ClientActionKind,
) -> M6ClientRequest {
    M6ClientRequest {
        request_id: req_id.to_string(),
        actor_player_id: s.player_id.clone(),
        session_id: s.session_id.clone(),
        session_token: s.session_token.clone(),
        reconnect_epoch: epoch_override.unwrap_or(s.reconnect_epoch),
        action,
    }
}

fn finish(s: &mut ClientRunState, exit_writer: &mut MessageWriter<AppExit>, status: &str) {
    if s.finished {
        return;
    }
    s.finished = true;
    let out = json!({
        "script": s.script,
        "player_id": s.player_id,
        "session_id": s.session_id,
        "session_token": s.session_token,
        "pid": std::process::id(),
        "status": status,
        "reconnect_epoch": s.reconnect_epoch,
        "revision": s.revision,
        "world_sha256": s.world_sha256,
        "populated_domains": s.populated_domains,
        "structures_count": s.structures_count,
        "smelter_status": s.smelter_status,
        "smelter_ingots": s.smelter_ingots,
        "gamma_wood": s.gamma_wood,
        "conserved": s.conserved,
        "initial_reconnect_revision": s.initial_reconnect_revision,
        "initial_reconnect_smelter_status": s.initial_reconnect_smelter_status,
        "initial_reconnect_smelter_ingots": s.initial_reconnect_smelter_ingots,
        "initial_reconnect_world_sha256": s.initial_reconnect_world_sha256,
        "latencies_ms": s.latencies_ms,
        "replayed_idempotent_count": s.replayed_idempotent_count,
        "epoch_mismatch_denied": s.epoch_mismatch_denied,
        "stale_session_denied": s.stale_session_denied,
        "stale_epoch_denied": s.stale_epoch_denied,
        "unauthorized_denied": s.unauthorized_denied,
        "auth_denied": s.auth_denied,
        "auth_denied_reason": s.auth_denied_reason,
    });
    println!("{}", out);
    let _ = std::io::stdout().flush();
    if status == "ok" {
        exit_writer.write(AppExit::Success);
    } else {
        exit_writer.write(AppExit::from_code(1));
    }
}

fn client_update(
    mut s: ResMut<ClientRunState>,
    mut q_cli: Query<
        (
            &mut MessageSender<M6WireFrame>,
            Option<&mut MessageReceiver<M6WireFrame>>,
        ),
        (With<Client>, With<Connected>),
    >,
    mut exit_writer: MessageWriter<AppExit>,
) {
    if s.finished {
        return;
    }
    if s.start_instant.elapsed().as_millis() as u64 >= s.timeout_ms {
        finish(&mut s, &mut exit_writer, "timeout");
        return;
    }

    let Ok((mut sender, recv_opt)) = q_cli.single_mut() else {
        return;
    };

    let mut incoming = Vec::new();
    if let Some(mut recv) = recv_opt {
        for f in recv.receive() {
            if let Ok(m) = serde_json::from_slice::<ServerNetMsg>(&f.0) {
                incoming.push(m);
            }
        }
    }

    for msg in incoming {
        match msg {
            ServerNetMsg::AuthAck {
                session_token,
                reconnect_epoch,
                revision,
                world_sha256,
                sent_ms,
                ..
            } => {
                s.latencies_ms.push(now_ms().saturating_sub(sent_ms));
                s.session_token = session_token;
                s.reconnect_epoch = reconnect_epoch;
                s.revision = revision;
                s.world_sha256 = world_sha256;
                s.waiting_reply = false;
                s.step += 1;
            }
            ServerNetMsg::AuthDenied { reason, sent_ms } => {
                s.latencies_ms.push(now_ms().saturating_sub(sent_ms));
                s.auth_denied = true;
                s.auth_denied_reason = Some(reason);
                if s.script == "expect_auth_denied" {
                    finish(&mut s, &mut exit_writer, "ok");
                } else {
                    finish(&mut s, &mut exit_writer, "auth_denied");
                }
                return;
            }
            ServerNetMsg::ActionAck {
                receipt,
                smelter_ingots,
                structures_count,
                sent_ms,
            } => {
                s.latencies_ms.push(now_ms().saturating_sub(sent_ms));
                s.revision = receipt.revision;
                s.world_sha256 = receipt.world_sha256;
                s.smelter_ingots = smelter_ingots;
                s.structures_count = structures_count;
                if receipt.replayed_idempotent {
                    s.replayed_idempotent_count += 1;
                }
                match receipt.denial_code.as_deref() {
                    Some("SESSION_EPOCH_MISMATCH") => {
                        s.epoch_mismatch_denied = true;
                    }
                    Some("INVALID_SESSION_TOKEN") => {
                        s.stale_session_denied = true;
                    }
                    Some("STALE_RECONNECT_EPOCH") => {
                        s.stale_epoch_denied = true;
                    }
                    Some("PERMISSION_DENIED") => {
                        s.unauthorized_denied = true;
                    }
                    _ => {}
                }
                s.waiting_reply = false;
                s.step += 1;
            }
            ServerNetMsg::SnapshotAck {
                revision,
                world_sha256,
                populated_domains,
                structures_count,
                smelter_status,
                smelter_ingots,
                gamma_wood,
                conserved,
                sent_ms,
                ..
            } => {
                s.latencies_ms.push(now_ms().saturating_sub(sent_ms));
                if s.script == "m6_16_reconnect" && s.step == 1 && s.initial_reconnect_smelter_status.is_none() {
                    s.initial_reconnect_revision = Some(revision);
                    s.initial_reconnect_smelter_status = Some(smelter_status.clone());
                    s.initial_reconnect_smelter_ingots = Some(smelter_ingots);
                    s.initial_reconnect_world_sha256 = Some(world_sha256.clone());
                }
                s.revision = revision;
                s.world_sha256 = world_sha256;
                s.populated_domains = populated_domains;
                s.structures_count = structures_count;
                s.smelter_status = smelter_status;
                s.smelter_ingots = smelter_ingots;
                s.gamma_wood = gamma_wood;
                s.conserved = conserved;
                s.waiting_reply = false;
                s.step += 1;
            }
            ServerNetMsg::ShutdownAck => {
                finish(&mut s, &mut exit_writer, "ok");
                return;
            }
        }
    }

    if s.waiting_reply {
        return;
    }

    if s.script == "shutdown" {
        send_msg(&mut sender, &ClientNetMsg::RequestShutdown);
        s.waiting_reply = true;
        return;
    }

    // Step 0 for all scripts: Auth
    if s.step == 0 {
        send_msg(
            &mut sender,
            &ClientNetMsg::Auth {
                player_id: s.player_id.clone(),
                session_id: s.session_id.clone(),
                bump_reconnect: s.bump_reconnect,
                sent_ms: now_ms(),
            },
        );
        s.waiting_reply = true;
        return;
    }

    match s.script.as_str() {
        "expect_auth_denied" => {
            // If we ever reach step 1, server unexpectedly granted AuthAck!
            finish(&mut s, &mut exit_writer, "unexpected_auth_ack");
        }
        // M6-015 Client 1 (player_alpha): gather 4 iron_ore + 1 coal, place shared smelter, contribute & start batch
        "m6_15_alpha" => match s.step {
            1 => {
                let req = mk_req(&s, "m615-a-1", None, ClientActionKind::GatherDeposit { deposit_id: "dep.iron.01".into(), qty: 4 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                let req = mk_req(&s, "m615-a-2", None, ClientActionKind::GatherDeposit { deposit_id: "dep.coal.01".into(), qty: 1 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            3 => {
                let req = mk_req(&s, "m615-a-3", None, ClientActionKind::PlaceStructure {
                    entity_id: "smelter.shared.01".into(),
                    build_id: "build.smelter".into(),
                    x_mm: 100_000,
                    y_mm: 100_000,
                    z_mm: 10_000,
                    yaw_deg: 0,
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            4 => {
                let req = mk_req(&s, "m615-a-4", None, ClientActionKind::ContributeMachineInput {
                    machine_id: "smelter.shared.01".into(),
                    item_id: "resource.iron_ore".into(),
                    qty: 4,
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            5 => {
                let req = mk_req(&s, "m615-a-5", None, ClientActionKind::ContributeMachineInput {
                    machine_id: "smelter.shared.01".into(),
                    item_id: "resource.coal".into(),
                    qty: 1,
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            6 => {
                let req = mk_req(&s, "m615-a-6", None, ClientActionKind::StartMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-1".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            7 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-015 Client 2 (player_beta): observes placed smelter + running batch, contributes shared 4 iron_ore + 1 coal, completes batch 1!
        "m6_15_beta" => match s.step {
            1 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                let req = mk_req(&s, "m615-b-1", None, ClientActionKind::GatherDeposit { deposit_id: "dep.iron.01".into(), qty: 4 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            3 => {
                let req = mk_req(&s, "m615-b-2", None, ClientActionKind::GatherDeposit { deposit_id: "dep.coal.01".into(), qty: 1 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            4 => {
                let req = mk_req(&s, "m615-b-3", None, ClientActionKind::ContributeMachineInput {
                    machine_id: "smelter.shared.01".into(),
                    item_id: "resource.iron_ore".into(),
                    qty: 4,
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            5 => {
                let req = mk_req(&s, "m615-b-4", None, ClientActionKind::ContributeMachineInput {
                    machine_id: "smelter.shared.01".into(),
                    item_id: "resource.coal".into(),
                    qty: 1,
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            6 => {
                let req = mk_req(&s, "m615-b-5", None, ClientActionKind::CompleteMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-1".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            7 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-015 Client 3 (player_gamma): gathers wood twice with SAME request_id (idempotent replay, zero dup!), observes final shared snapshot
        "m6_15_gamma" => match s.step {
            1 => {
                let req = mk_req(&s, "m615-g-1", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 6 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                let req = mk_req(&s, "m615-g-1", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 6 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            3 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // Final convergence observer used by any client to read authoritative final state
        "query_only" => match s.step {
            1 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-016 Part 1 (under 150ms RTT / 1% loss): start batch 2 (smelter becomes RUNNING), then disconnect WHILE RUNNING!
        "m6_16_disconnect" => match s.step {
            1 => {
                let req = mk_req(&s, "m616-start-2", None, ClientActionKind::StartMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-2".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-016 Part 2 (NEW OS process, bumped reconnect_epoch=2, 150ms/1% loss):
        // Step 1: capture initial_reconnect_smelter_status == "running" BEFORE batch completion!
        // Step 2: repeat m616-start-2 -> idempotent replay (0 double debit)
        // Step 3: complete batch 2 (+4 ingots -> 8)
        // Step 4: repeat m616-complete-2 -> idempotent replay (0 duplicate output)
        // Step 5: current epoch-2 session spoofing reconnect_epoch=1 -> SESSION_EPOCH_MISMATCH
        // Step 6: revoked epoch-1 session (s-alpha-16a) spoofing reconnect_epoch=2 -> INVALID_SESSION_TOKEN
        // Steps 7..16: status snapshots exercising reliable channel over 150ms/1% loss proxy
        "m6_16_reconnect" => match s.step {
            1 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                let req = mk_req(&s, "m616-start-2", None, ClientActionKind::StartMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-2".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            3 => {
                let req = mk_req(&s, "m616-complete-2", None, ClientActionKind::CompleteMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-2".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            4 => {
                let req = mk_req(&s, "m616-complete-2", None, ClientActionKind::CompleteMachineBatch {
                    machine_id: "smelter.shared.01".into(),
                    op_id: "op-shared-2".into(),
                });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            5 => {
                // Current epoch-2 session sending reconnect_epoch=1 -> SESSION_EPOCH_MISMATCH
                let req = mk_req(&s, "m616-epoch-mismatch", Some(1), ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 1 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            6 => {
                // Revoked prior epoch-1 session spoofing reconnect_epoch=2 -> INVALID_SESSION_TOKEN
                let stale_sid = s.stale_session_id.clone().expect("--stale-session required for m6_16_reconnect");
                let stale_tok = s.stale_session_token.clone().expect("--stale-token required for m6_16_reconnect");
                let req = M6ClientRequest {
                    request_id: "m616-stale-session".into(),
                    actor_player_id: s.player_id.clone(),
                    session_id: stale_sid,
                    session_token: stale_tok,
                    reconnect_epoch: s.reconnect_epoch,
                    action: ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 1 },
                };
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            7..=16 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-019 SIGKILL trigger before commit
        "m6_19_trigger_pre" => {
            if s.step == 1 {
                let req = mk_req(&s, "req-crash-pre", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 3 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
        }
        // M6-019 Post-torn-tail real WAL commit (appends BumpReconnectEpoch + ClientAction onto repaired world.wal!)
        "m6_19_post_torn_commit" => match s.step {
            1 => {
                let req = mk_req(&s, "req-post-torn-1", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 2 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        // M6-019 SIGKILL trigger after commit before ACK
        "m6_19_trigger_post" => {
            if s.step == 1 {
                let req = mk_req(&s, "req-crash-post", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 5 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
        }
        // M6-019 Retry after post_commit SIGKILL restart -> MUST replay idempotently with 0 duplicate gather!
        "m6_19_retry_post" => match s.step {
            1 => {
                let req = mk_req(&s, "req-crash-post", None, ClientActionKind::GatherDeposit { deposit_id: "dep.wood.01".into(), qty: 5 });
                send_msg(&mut sender, &ClientNetMsg::SubmitAction { request: req, sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            2 => {
                send_msg(&mut sender, &ClientNetMsg::QuerySnapshot { sent_ms: now_ms() });
                s.waiting_reply = true;
            }
            _ => finish(&mut s, &mut exit_writer, "ok"),
        },
        other => panic!("unknown --script={}", other),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let server_addr: SocketAddr = parse_arg(&args, "--server=").expect("--server required").parse().expect("bad --server");
    let client_id: u64 = parse_arg(&args, "--client-id=").and_then(|s| s.parse().ok()).unwrap_or(101);
    let player_id = parse_arg(&args, "--player=").unwrap_or_else(|| "player_alpha".to_string());
    let session_id = parse_arg(&args, "--session=").unwrap_or_else(|| format!("sess-{}", player_id));
    let script = parse_arg(&args, "--script=").expect("--script required");
    let bump_reconnect = args.iter().any(|a| a == "--bump-reconnect");
    let stale_session_id = parse_arg(&args, "--stale-session=");
    let stale_session_token = parse_arg(&args, "--stale-token=");
    let timeout_ms: u64 = parse_arg(&args, "--timeout-ms=").and_then(|s| s.parse().ok()).unwrap_or(20_000);

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.add_plugins(ClientPlugins {
        tick_duration: Duration::from_millis(16),
    });
    register_m6_protocol(&mut app);

    app.insert_resource(ClientCfg { server_addr, client_id });
    app.insert_resource(ClientRunState {
        script,
        player_id,
        session_id,
        bump_reconnect,
        stale_session_id,
        stale_session_token,
        step: 0,
        waiting_reply: false,
        session_token: String::new(),
        reconnect_epoch: 1,
        revision: 0,
        world_sha256: String::new(),
        populated_domains: 0,
        structures_count: 0,
        smelter_status: String::new(),
        smelter_ingots: 0,
        gamma_wood: 0,
        conserved: false,
        initial_reconnect_revision: None,
        initial_reconnect_smelter_status: None,
        initial_reconnect_smelter_ingots: None,
        initial_reconnect_world_sha256: None,
        latencies_ms: Vec::new(),
        replayed_idempotent_count: 0,
        epoch_mismatch_denied: false,
        stale_session_denied: false,
        stale_epoch_denied: false,
        unauthorized_denied: false,
        auth_denied: false,
        auth_denied_reason: None,
        start_instant: Instant::now(),
        timeout_ms,
        finished: false,
    });

    app.add_systems(Startup, start_client);
    app.add_systems(Update, client_update);
    app.run();
}

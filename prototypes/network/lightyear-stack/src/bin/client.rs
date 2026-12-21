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
use wf_authority_core::envelope::{CommandEnvelope, DenialCode, Operation};
use wf_authority_core::identity::Vec3Pos;
use wf_lightyear_stack::{now_ms, register_protocol, M2ReliableChannel, WireFrame};
use wf_net_common::{
    ClientWireMsg, ServerWireMsg, OWNER_PRIVATE_SECRET, PRIVATE_KEY, PROTOCOL_ID, SHARED_SECRET,
};

#[derive(Resource)]
struct ClientConfigRes {
    server_addr: SocketAddr,
    client_id: u64,
}

#[derive(Resource)]
struct ClientState {
    role: String,
    target_session: String,
    scale_count: usize,
    start_instant: Instant,
    timeout_ms: u64,
    phase: usize,
    waiting_reply: bool,
    timer: Instant,
    session_token: String,
    reconnect_epoch: u64,
    known_revision: u64,
    final_stock: u32,
    structures_count: usize,
    state_digest: String,
    ack_latencies_ms: Vec<u64>,
    owner_secret_visible: bool,
    owner_secret_leaked: bool,
    duplicate_replayed: bool,
    take_accepted: bool,
    take_denial_reason: Option<String>,
    stale_retries: u32,
    unauthorized_accepted: u64,
    denials_seen: u64,
    discarded_stale_client: bool,
    reconnect_converged: bool,
    malformed_rejections: u64,
    oversized_rejections: u64,
    rate_limited_rejections: u64,
    queue_overflow_rejections: u64,
    accepted_count: u64,
    telemetry_ticks_received: u64,
    synthetic_ack: Option<(usize, bool, usize, u32)>,
    revoked_confirmed: bool,
    post_revoke_accepted: bool,
    post_revoke_denial: Option<String>,
    rejected_auth: bool,
    rejected_forged_take: bool,
    last_take_env: Option<CommandEnvelope>,
    last_place_env: Option<CommandEnvelope>,
    last_sent_move_req: u64,
    finished: bool,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn start_client(mut commands: Commands, cfg: Res<ClientConfigRes>) {
    let net_client = NetcodeClient::new(
        Authentication::Manual {
            server_addr: cfg.server_addr,
            client_id: cfg.client_id,
            private_key: PRIVATE_KEY,
            protocol_id: PROTOCOL_ID,
        },
        lightyear::prelude::client::NetcodeConfig::default(),
    )
    .expect("create NetcodeClient");

    let cli_ent = commands
        .spawn((
            net_client,
            LocalAddr("127.0.0.1:0".parse().unwrap()),
            UdpIo::default(),
        ))
        .id();
    commands.trigger(Connect { entity: cli_ent });
}

fn send_msg(sender: &mut MessageSender<WireFrame>, msg: &ClientWireMsg) {
    if let Ok(bytes) = serde_json::to_vec(msg) {
        let _ = sender.send::<M2ReliableChannel>(WireFrame(bytes));
    }
}

fn make_env(
    actor: &str,
    session_id: &str,
    token: &str,
    req_id: &str,
    epoch: u64,
    expected_rev: u64,
    op: Operation,
) -> CommandEnvelope {
    CommandEnvelope {
        schema_version: 1,
        actor_player_id: actor.to_string(),
        session_id: session_id.to_string(),
        session_token: token.to_string(),
        request_id: req_id.to_string(),
        reconnect_epoch: epoch,
        expected_revision: expected_rev,
        payload_bytes: 256,
        operation: op,
    }
}

fn finish_and_print(state: &mut ClientState, exit_writer: &mut MessageWriter<AppExit>, timed_out: bool) {
    if state.finished {
        return;
    }
    state.finished = true;
    let status = if timed_out { "timeout" } else { "ok" };
    let out = json!({
        "engine": "BEVY",
        "stack": "LIGHTYEAR",
        "role": state.role,
        "pid": std::process::id(),
        "status": status,
        "ack_latencies_ms": state.ack_latencies_ms,
        "owner_secret_visible": state.owner_secret_visible,
        "owner_secret_leaked": state.owner_secret_leaked,
        "duplicate_replayed": state.duplicate_replayed,
        "take_accepted": state.take_accepted,
        "take_denial_reason": state.take_denial_reason,
        "unauthorized_accepted": state.unauthorized_accepted,
        "denials_seen": state.denials_seen,
        "final_stock": state.final_stock,
        "structures_count": state.structures_count,
        "revision": state.known_revision,
        "state_digest": state.state_digest,
        "discarded_stale_client": state.discarded_stale_client,
        "reconnect_converged": state.reconnect_converged,
        "malformed_rejections": state.malformed_rejections,
        "oversized_rejections": state.oversized_rejections,
        "rate_limited_rejections": state.rate_limited_rejections,
        "queue_overflow_rejections": state.queue_overflow_rejections,
        "accepted_count": state.accepted_count,
        "telemetry_ticks_received": state.telemetry_ticks_received,
        "synthetic_ack": state.synthetic_ack.map(|(c, ok, pq, sr)| json!({
            "count": c, "conserved": ok, "peak_queue_depth": pq, "stock_remaining": sr
        })),
        "revoked_confirmed": state.revoked_confirmed,
        "post_revoke_accepted": state.post_revoke_accepted,
        "post_revoke_denial": state.post_revoke_denial,
        "rejected_auth": state.rejected_auth,
        "rejected_forged_take": state.rejected_forged_take
    });
    println!("{}", out);
    let _ = std::io::stdout().flush();
    exit_writer.write(AppExit::Success);
}

fn client_update(
    mut state: ResMut<ClientState>,
    mut q_cli: Query<
        (
            &mut MessageSender<WireFrame>,
            Option<&mut MessageReceiver<WireFrame>>,
        ),
        (With<Client>, With<Connected>),
    >,
    mut exit_writer: MessageWriter<AppExit>,
) {
    if state.finished {
        return;
    }
    if state.start_instant.elapsed().as_millis() as u64 >= state.timeout_ms {
        finish_and_print(&mut state, &mut exit_writer, true);
        return;
    }

    let Ok((mut sender, recv_opt)) = q_cli.single_mut() else {
        return;
    };

    // 1. Collect all incoming messages every frame (MessagePlugin clears receiver in Last)
    let mut incoming: Vec<ServerWireMsg> = Vec::new();
    if let Some(mut recv) = recv_opt {
        for frame in recv.receive() {
            if let Ok(msg) = serde_json::from_slice::<ServerWireMsg>(&frame.0) {
                incoming.push(msg);
            }
        }
    }

    // 2. Process incoming messages
    for msg in incoming {
        match msg {
            ServerWireMsg::Pong { client_send_ms, .. } => {
                state.ack_latencies_ms.push(now_ms().saturating_sub(client_send_ms));
                state.waiting_reply = false;
                state.phase += 1;
            }
            ServerWireMsg::AuthAck {
                player_id,
                session_token,
                reconnect_epoch,
                revision,
                stock_remaining,
                state_digest,
                owner_private_secret,
                ..
            } => {
                state.session_token = session_token;
                state.reconnect_epoch = reconnect_epoch;
                state.known_revision = revision;
                state.final_stock = stock_remaining;
                state.state_digest = state_digest;
                if player_id == "p1_miner" {
                    state.owner_secret_visible =
                        owner_private_secret.as_deref() == Some(OWNER_PRIVATE_SECRET);
                } else if owner_private_secret.is_some() {
                    state.owner_secret_leaked = true;
                }
                state.waiting_reply = false;
                state.phase += 1;
            }
            ServerWireMsg::EnvelopeAck {
                client_send_ms,
                receipt,
                stock_remaining,
                revision,
                state_digest,
                owner_private_secret,
                ..
            } => {
                let lat = now_ms().saturating_sub(client_send_ms);
                state.known_revision = revision;
                state.final_stock = stock_remaining;
                state.state_digest = state_digest;
                if state.role != "p1_core"
                    && state.role != "p1_reconnect"
                    && state.role != "static_idle"
                    && state.role != "active_sweep"
                    && state.role != "synthetic_scale"
                    && owner_private_secret.is_some()
                {
                    state.owner_secret_leaked = true;
                }
                if receipt.accepted {
                    state.accepted_count += 1;
                }
                match state.role.as_str() {
                    "p1_core" => {
                        state.ack_latencies_ms.push(lat);
                        if state.phase == 7 && receipt.accepted {
                            state.last_place_env = Some(make_env(
                                "p1_miner",
                                "sess_p1",
                                &state.session_token,
                                &format!("req_p1_place_{}", state.stale_retries),
                                state.reconnect_epoch,
                                receipt.pre_revision,
                                Operation::PlaceStructure {
                                    structure_id: "smelter_01".into(),
                                    archetype: "smelter".into(),
                                    pos: Vec3Pos { x: 2.0, y: 0.0, z: 0.0 },
                                },
                            ));
                            state.waiting_reply = false;
                            state.phase += 1;
                        } else if state.phase == 8 {
                            if receipt.denial_reason == Some(DenialCode::StaleRevision) && state.stale_retries < 4 {
                                state.stale_retries += 1;
                                state.waiting_reply = false;
                            } else {
                                state.take_accepted = receipt.accepted && !receipt.replayed_idempotent;
                                state.take_denial_reason = receipt.denial_reason.map(|d| format!("{d:?}"));
                                if !receipt.accepted {
                                    // p2_competitor won the concurrent TakeItem race; replay accepted PlaceStructure to verify idempotency
                                    if let Some(prev_place) = state.last_place_env.clone() {
                                        state.last_take_env = Some(prev_place);
                                    }
                                }
                                state.waiting_reply = false;
                                state.phase += 1;
                            }
                        } else if state.phase == 9 {
                            state.duplicate_replayed = receipt.replayed_idempotent;
                            state.waiting_reply = false;
                            state.phase += 1;
                        } else if receipt.denial_reason == Some(DenialCode::StaleRevision) && state.stale_retries < 4 {
                            state.stale_retries += 1;
                            state.waiting_reply = false;
                        } else {
                            state.waiting_reply = false;
                            state.phase += 1;
                        }
                    }
                    "p2_competitor" => {
                        state.ack_latencies_ms.push(lat);
                        if state.phase == 4 {
                            if receipt.denial_reason == Some(DenialCode::StaleRevision) && state.stale_retries < 5 {
                                state.stale_retries += 1;
                                state.waiting_reply = false;
                            } else {
                                state.take_accepted = receipt.accepted;
                                state.take_denial_reason = receipt.denial_reason.map(|d| format!("{d:?}"));
                                state.waiting_reply = false;
                                state.phase += 1;
                            }
                        } else if receipt.denial_reason == Some(DenialCode::StaleRevision) && state.stale_retries < 5 {
                            state.stale_retries += 1;
                            state.waiting_reply = false;
                        } else {
                            state.waiting_reply = false;
                            state.phase += 1;
                        }
                    }
                    "p3_visitor" => {
                        state.ack_latencies_ms.push(lat);
                        if receipt.accepted {
                            state.unauthorized_accepted += 1;
                        } else {
                            state.denials_seen += 1;
                        }
                        state.waiting_reply = false;
                        state.phase += 1;
                    }
                    "p1_reconnect" | "p4_observer" => {
                        state.ack_latencies_ms.push(lat);
                        state.waiting_reply = false;
                        state.phase += 1;
                    }
                    "abuse_probe" => {
                        if receipt.denial_reason == Some(DenialCode::RateLimitExceeded) {
                            state.rate_limited_rejections += 1;
                        } else if receipt.denial_reason == Some(DenialCode::PayloadTooLarge) {
                            state.oversized_rejections += 1;
                        }
                    }
                    "revoke_and_probe" => {
                        state.post_revoke_accepted = receipt.accepted;
                        state.post_revoke_denial = receipt.denial_reason.map(|d| format!("{d:?}"));
                        state.waiting_reply = false;
                        state.phase += 1;
                    }
                    "neg_reject_check" => {
                        if !receipt.accepted && receipt.denial_reason == Some(DenialCode::InvalidSessionToken) {
                            state.rejected_forged_take = true;
                        }
                        state.waiting_reply = false;
                        state.phase += 1;
                    }
                    _ => {}
                }
            }
            ServerWireMsg::Snapshot {
                target_player_id,
                revision,
                state_digest,
                stock_remaining,
                structures_count,
                discarded_stale_client,
                owner_private_secret,
                ..
            } => {
                state.known_revision = revision;
                state.state_digest = state_digest;
                state.final_stock = stock_remaining;
                state.structures_count = structures_count;
                if target_player_id == "p1_miner" {
                    state.owner_secret_visible =
                        owner_private_secret.as_deref() == Some(OWNER_PRIVATE_SECRET);
                } else if owner_private_secret.is_some() {
                    state.owner_secret_leaked = true;
                }
                if state.role == "p1_reconnect" {
                    state.discarded_stale_client = discarded_stale_client;
                    state.reconnect_converged = discarded_stale_client
                        && stock_remaining == 3
                        && structures_count >= 1
                        && !state.state_digest.is_empty();
                }
                state.waiting_reply = false;
                state.phase += 1;
            }
            ServerWireMsg::WireRejected { reason, .. } => {
                if state.role == "abuse_probe" {
                    if reason == "MalformedJsonPayload" {
                        state.malformed_rejections += 1;
                        if state.phase == 1 {
                            state.waiting_reply = false;
                            state.phase += 1;
                        }
                    } else if reason == "WirePayloadExceeds4096" {
                        state.oversized_rejections += 1;
                        if state.phase == 2 {
                            state.waiting_reply = false;
                            state.phase += 1;
                        }
                    } else if reason == "BoundedQueueFull" {
                        state.queue_overflow_rejections += 1;
                    }
                } else if state.role == "neg_reject_check" && reason == "UnknownPlayerOrSession" {
                    state.rejected_auth = true;
                    state.waiting_reply = false;
                    state.phase += 1;
                }
            }
            ServerWireMsg::SessionRevokedAck { revoked, .. } => {
                state.revoked_confirmed = revoked;
                state.waiting_reply = false;
                state.phase += 1;
            }
            ServerWireMsg::TelemetryTick { mode, .. } => {
                if mode == "active" {
                    state.telemetry_ticks_received += 1;
                } else if mode == "idle" && (state.role == "static_idle" || state.role == "active_sweep") {
                    if state.phase == 1 {
                        state.waiting_reply = false;
                        state.phase += 1;
                        state.timer = Instant::now();
                    } else if state.role == "active_sweep" && state.phase == 3 {
                        state.waiting_reply = false;
                        state.phase += 1;
                    }
                } else if mode == "shutdown" && state.role == "shutdown" {
                    finish_and_print(&mut state, &mut exit_writer, false);
                    return;
                }
            }
            ServerWireMsg::SyntheticScaleAck {
                count,
                conserved,
                peak_queue_depth,
                stock_remaining,
            } => {
                state.synthetic_ack = Some((count, conserved, peak_queue_depth, stock_remaining));
                state.waiting_reply = false;
                state.phase += 1;
            }
        }
    }

    // 3. Drive role state machine
    if state.waiting_reply {
        if state.role == "shutdown" && state.timer.elapsed() >= Duration::from_millis(450) {
            finish_and_print(&mut state, &mut exit_writer, false);
        }
        return;
    }

    match state.role.as_str() {
        "p1_core" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                state.waiting_reply = true;
            }
            1..=3 => {
                send_msg(&mut sender, &ClientWireMsg::Ping { seq: state.phase as u64, client_send_ms: now_ms() });
                state.waiting_reply = true;
            }
            4..=6 => {
                let dx = if state.phase == 6 { 0.2 } else { 0.5 };
                let rid = format!("req_p1_mv_{}_{}", state.phase, state.stale_retries);
                let env = make_env("p1_miner", "sess_p1", &state.session_token, &rid, state.reconnect_epoch, state.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: dx, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            7 => {
                let rid = format!("req_p1_place_{}", state.stale_retries);
                let env = make_env("p1_miner", "sess_p1", &state.session_token, &rid, state.reconnect_epoch, state.known_revision, Operation::PlaceStructure { structure_id: "smelter_01".into(), archetype: "smelter".into(), pos: Vec3Pos { x: 2.0, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            8 => {
                let rid = if state.stale_retries == 0 { "req_take_compete_p1".to_string() } else { format!("req_take_compete_p1_r{}", state.stale_retries) };
                let env = make_env("p1_miner", "sess_p1", &state.session_token, &rid, state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 7, target_pos: Vec3Pos { x: 1.5, y: 0.0, z: 0.0 } });
                state.last_take_env = Some(env.clone());
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            9 => {
                // Exact duplicate resend -> must hit idempotent replay cache
                let env = state.last_take_env.clone().unwrap();
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            10 => {
                send_msg(&mut sender, &ClientWireMsg::GetSnapshot { player_id: "p1_miner".into(), stale_client_stock: None, client_known_revision: state.known_revision });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "p2_competitor" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: "sess_p2".into() });
                state.waiting_reply = true;
            }
            1..=2 => {
                send_msg(&mut sender, &ClientWireMsg::Ping { seq: 100 + state.phase as u64, client_send_ms: now_ms() });
                state.waiting_reply = true;
            }
            3 => {
                let rid = format!("req_p2_mv_{}", state.stale_retries);
                let env = make_env("p2_builder", "sess_p2", &state.session_token, &rid, state.reconnect_epoch, state.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.25, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            4 => {
                let rid = if state.stale_retries == 0 { "req_take_compete_p2".to_string() } else { format!("req_take_compete_p2_r{}", state.stale_retries) };
                let env = make_env("p2_builder", "sess_p2", &state.session_token, &rid, state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 7, target_pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            5 => {
                send_msg(&mut sender, &ClientWireMsg::GetSnapshot { player_id: "p2_builder".into(), stale_client_stock: None, client_known_revision: state.known_revision });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "p3_visitor" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p3_visitor".into(), session_id: "sess_vis".into() });
                state.waiting_reply = true;
            }
            1 => {
                let env = make_env("p3_visitor", "sess_vis", &state.session_token, "req_vis_take", state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 5, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            2 => {
                let env = make_env("p3_visitor", "sess_vis", &state.session_token, "req_vis_place", state.reconnect_epoch, state.known_revision, Operation::PlaceStructure { structure_id: "illegal_box".into(), archetype: "box".into(), pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            3 => {
                let env = make_env("p1_miner", "sess_p1", "forged_bad_mac_0000", "req_vis_forged", 1, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            4 => {
                send_msg(&mut sender, &ClientWireMsg::GetSnapshot { player_id: "p3_visitor".into(), stale_client_stock: None, client_known_revision: state.known_revision });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "p1_reconnect" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                state.waiting_reply = true;
            }
            1 => {
                send_msg(&mut sender, &ClientWireMsg::GetSnapshot { player_id: "p1_miner".into(), stale_client_stock: Some(99), client_known_revision: 0 });
                state.waiting_reply = true;
            }
            2 => {
                let env = make_env("p1_miner", "sess_p1", &state.session_token, "req_p1_reconn_sync", state.reconnect_epoch, 0, Operation::ReconnectSync { client_known_revision: 0 });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            3 => {
                let env = make_env("p1_miner", "sess_p1", &state.session_token, "req_p1_reconn_mv", state.reconnect_epoch, state.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "p4_observer" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: "sess_p2".into() });
                state.waiting_reply = true;
            }
            1..=3 => {
                send_msg(&mut sender, &ClientWireMsg::Ping { seq: 400 + state.phase as u64, client_send_ms: now_ms() });
                state.waiting_reply = true;
            }
            4 => {
                send_msg(&mut sender, &ClientWireMsg::GetSnapshot { player_id: "p2_builder".into(), stale_client_stock: None, client_known_revision: state.known_revision });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "abuse_probe" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p3_visitor".into(), session_id: "sess_vis".into() });
                state.waiting_reply = true;
            }
            1 => {
                let _ = sender.send::<M2ReliableChannel>(WireFrame(b"{not-valid-json-m2-probe".to_vec()));
                state.waiting_reply = true;
            }
            2 => {
                let env = make_env("p3_visitor", "sess_vis", &state.session_token, "req_oversized", state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                let msg = ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: "X".repeat(4800) };
                send_msg(&mut sender, &msg);
                state.waiting_reply = true;
            }
            3 => {
                // Burst 110 valid-sized unauthorized TakeItem commands in a single frame to exceed MAX_QUEUE_DEPTH (64) and rate limit (20)
                for i in 0..110 {
                    let env = make_env("p3_visitor", "sess_vis", &state.session_token, &format!("req_flood_{i}"), state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                    send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                }
                state.timer = Instant::now();
                state.phase = 4;
            }
            4 => {
                if state.timer.elapsed() >= Duration::from_millis(1600) {
                    finish_and_print(&mut state, &mut exit_writer, false);
                }
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "static_idle" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                state.waiting_reply = true;
            }
            1 => {
                send_msg(&mut sender, &ClientWireMsg::SetBroadcastMode { mode: "idle".into() });
                state.waiting_reply = true;
            }
            2 => {
                if state.timer.elapsed() >= Duration::from_millis(2000) {
                    finish_and_print(&mut state, &mut exit_writer, false);
                }
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "active_sweep" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                state.waiting_reply = true;
            }
            1 => {
                send_msg(&mut sender, &ClientWireMsg::SetBroadcastMode { mode: "active".into() });
                state.timer = Instant::now();
                state.phase = 2;
            }
            2 => {
                let elapsed = state.timer.elapsed().as_millis() as u64;
                let target_moves = elapsed / 250;
                if target_moves > state.last_sent_move_req && state.last_sent_move_req < 8 {
                    state.last_sent_move_req += 1;
                    let env = make_env("p1_miner", "sess_p1", &state.session_token, &format!("req_act_mv_{}", state.last_sent_move_req), state.reconnect_epoch, state.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.05, y: 0.0, z: 0.0 } });
                    send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                }
                if elapsed >= 2000 {
                    send_msg(&mut sender, &ClientWireMsg::SetBroadcastMode { mode: "idle".into() });
                    state.waiting_reply = true;
                    state.phase = 3;
                }
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "synthetic_scale" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                state.waiting_reply = true;
            }
            1 => {
                send_msg(&mut sender, &ClientWireMsg::RunSyntheticScale { count: state.scale_count });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "revoke_and_probe" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: state.target_session.clone() });
                state.waiting_reply = true;
            }
            1 => {
                send_msg(&mut sender, &ClientWireMsg::RevokeSession { target_session_id: state.target_session.clone(), admin_secret: SHARED_SECRET.into() });
                state.waiting_reply = true;
            }
            2 => {
                let env = make_env("p2_builder", &state.target_session, &state.session_token, "req_after_revoke", state.reconnect_epoch, state.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "neg_reject_check" => match state.phase {
            0 => {
                send_msg(&mut sender, &ClientWireMsg::AuthHello { player_id: "nobody".into(), session_id: "sess_bad".into() });
                state.waiting_reply = true;
            }
            1 => {
                let env = make_env("p1_miner", "sess_p1", "bad_forged_mac", "req_neg_forged", 1, 1, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut sender, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                state.waiting_reply = true;
            }
            _ => finish_and_print(&mut state, &mut exit_writer, false),
        },
        "shutdown" => {
            send_msg(&mut sender, &ClientWireMsg::ShutdownServer { admin_secret: SHARED_SECRET.into() });
            state.timer = Instant::now();
            state.waiting_reply = true;
        }
        _ => finish_and_print(&mut state, &mut exit_writer, false),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let server_addr: SocketAddr = parse_arg(&args, "--server=")
        .expect("--server=<ip:port> required")
        .parse()
        .expect("invalid --server");
    let client_id: u64 = parse_arg(&args, "--client-id=")
        .and_then(|s| s.parse().ok())
        .unwrap_or(101);
    let role = parse_arg(&args, "--role=").unwrap_or_else(|| "p1_core".to_string());
    let timeout_ms: u64 = parse_arg(&args, "--timeout-ms=")
        .and_then(|s| s.parse().ok())
        .unwrap_or(15000);
    let target_session = parse_arg(&args, "--target-session=").unwrap_or_else(|| "sess_p2".to_string());
    let scale_count: usize = parse_arg(&args, "--scale-count=")
        .and_then(|s| s.parse().ok())
        .unwrap_or(16);

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.add_plugins(ClientPlugins {
        tick_duration: Duration::from_millis(16),
    });
    register_protocol(&mut app);

    app.insert_resource(ClientConfigRes {
        server_addr,
        client_id,
    });
    app.insert_resource(ClientState {
        role,
        target_session,
        scale_count,
        start_instant: Instant::now(),
        timeout_ms,
        phase: 0,
        waiting_reply: false,
        timer: Instant::now(),
        session_token: String::new(),
        reconnect_epoch: 1,
        known_revision: 1,
        final_stock: 0,
        structures_count: 0,
        state_digest: String::new(),
        ack_latencies_ms: Vec::new(),
        owner_secret_visible: false,
        owner_secret_leaked: false,
        duplicate_replayed: false,
        take_accepted: false,
        take_denial_reason: None,
        stale_retries: 0,
        unauthorized_accepted: 0,
        denials_seen: 0,
        discarded_stale_client: false,
        reconnect_converged: false,
        malformed_rejections: 0,
        oversized_rejections: 0,
        rate_limited_rejections: 0,
        queue_overflow_rejections: 0,
        accepted_count: 0,
        telemetry_ticks_received: 0,
        synthetic_ack: None,
        revoked_confirmed: false,
        post_revoke_accepted: false,
        post_revoke_denial: None,
        rejected_auth: false,
        rejected_forged_take: false,
        last_take_env: None,
        last_place_env: None,
        last_sent_move_req: 0,
        finished: false,
    });

    app.add_systems(Startup, start_client);
    app.add_systems(Update, client_update);
    app.run();
}

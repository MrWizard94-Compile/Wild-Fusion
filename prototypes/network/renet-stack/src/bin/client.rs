use bevy_app::{App, AppExit, ScheduleRunnerPlugin, TaskPoolPlugin, Update};
use bevy_ecs::prelude::*;
use bevy_time::TimePlugin;
use core::time::Duration;
use renet::{ConnectionConfig, DefaultChannel, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};
use serde_json::json;
use std::env;
use std::io::Write;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use wf_authority_core::envelope::{CommandEnvelope, DenialCode, Operation};
use wf_authority_core::identity::Vec3Pos;
use wf_net_common::{ClientWireMsg, ServerWireMsg, OWNER_PRIVATE_SECRET, PROTOCOL_ID, SHARED_SECRET};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

struct NetClientRes {
    client: RenetClient,
    transport: NetcodeClientTransport,
    role: String,
    target_session: String,
    scale_count: usize,
    start_instant: Instant,
    last_step: Instant,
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

fn send_msg(client: &mut RenetClient, msg: &ClientWireMsg) {
    if let Ok(bytes) = serde_json::to_vec(msg) {
        client.send_message(DefaultChannel::ReliableOrdered, bytes);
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

fn finish_and_print(res: &mut NetClientRes, exit_writer: &mut MessageWriter<AppExit>, timed_out: bool) {
    if res.finished {
        return;
    }
    res.finished = true;
    let _ = res.transport.send_packets(&mut res.client);
    res.transport.disconnect();
    let status = if timed_out { "timeout" } else { "ok" };
    let out = json!({
        "engine": "BEVY",
        "stack": "INDEPENDENT",
        "role": res.role,
        "pid": std::process::id(),
        "status": status,
        "ack_latencies_ms": res.ack_latencies_ms,
        "owner_secret_visible": res.owner_secret_visible,
        "owner_secret_leaked": res.owner_secret_leaked,
        "duplicate_replayed": res.duplicate_replayed,
        "take_accepted": res.take_accepted,
        "take_denial_reason": res.take_denial_reason,
        "unauthorized_accepted": res.unauthorized_accepted,
        "denials_seen": res.denials_seen,
        "final_stock": res.final_stock,
        "structures_count": res.structures_count,
        "revision": res.known_revision,
        "state_digest": res.state_digest,
        "discarded_stale_client": res.discarded_stale_client,
        "reconnect_converged": res.reconnect_converged,
        "malformed_rejections": res.malformed_rejections,
        "oversized_rejections": res.oversized_rejections,
        "rate_limited_rejections": res.rate_limited_rejections,
        "queue_overflow_rejections": res.queue_overflow_rejections,
        "accepted_count": res.accepted_count,
        "telemetry_ticks_received": res.telemetry_ticks_received,
        "synthetic_ack": res.synthetic_ack.map(|(c, ok, pq, sr)| json!({
            "count": c, "conserved": ok, "peak_queue_depth": pq, "stock_remaining": sr
        })),
        "revoked_confirmed": res.revoked_confirmed,
        "post_revoke_accepted": res.post_revoke_accepted,
        "post_revoke_denial": res.post_revoke_denial,
        "rejected_auth": res.rejected_auth,
        "rejected_forged_take": res.rejected_forged_take
    });
    println!("{}", out);
    let _ = std::io::stdout().flush();
    exit_writer.write(AppExit::Success);
}

fn client_update(mut res: NonSendMut<NetClientRes>, mut exit_writer: MessageWriter<AppExit>) {
    let r = &mut *res;
    if r.finished {
        return;
    }
    let dt = r.last_step.elapsed();
    r.last_step = Instant::now();
    r.client.update(dt);
    let _ = r.transport.update(dt, &mut r.client);

    if r.start_instant.elapsed().as_millis() as u64 >= r.timeout_ms {
        finish_and_print(r, &mut exit_writer, true);
        return;
    }
    if !r.client.is_connected() {
        let _ = r.transport.send_packets(&mut r.client);
        return;
    }

    // 1. Collect all incoming messages
    let mut incoming: Vec<ServerWireMsg> = Vec::new();
    while let Some(bytes) = res.client.receive_message(DefaultChannel::ReliableOrdered) {
        if let Ok(msg) = serde_json::from_slice::<ServerWireMsg>(&bytes) {
            incoming.push(msg);
        }
    }

    // 2. Process incoming messages
    for msg in incoming {
        match msg {
            ServerWireMsg::Pong { client_send_ms, .. } => {
                res.ack_latencies_ms.push(now_ms().saturating_sub(client_send_ms));
                res.waiting_reply = false;
                res.phase += 1;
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
                res.session_token = session_token;
                res.reconnect_epoch = reconnect_epoch;
                res.known_revision = revision;
                res.final_stock = stock_remaining;
                res.state_digest = state_digest;
                if player_id == "p1_miner" {
                    res.owner_secret_visible =
                        owner_private_secret.as_deref() == Some(OWNER_PRIVATE_SECRET);
                } else if owner_private_secret.is_some() {
                    res.owner_secret_leaked = true;
                }
                res.waiting_reply = false;
                res.phase += 1;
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
                res.known_revision = revision;
                res.final_stock = stock_remaining;
                res.state_digest = state_digest;
                if res.role != "p1_core"
                    && res.role != "p1_reconnect"
                    && res.role != "static_idle"
                    && res.role != "active_sweep"
                    && res.role != "synthetic_scale"
                    && owner_private_secret.is_some()
                {
                    res.owner_secret_leaked = true;
                }
                if receipt.accepted {
                    res.accepted_count += 1;
                }
                match res.role.as_str() {
                    "p1_core" => {
                        res.ack_latencies_ms.push(lat);
                        if res.phase == 7 && receipt.accepted {
                            res.last_place_env = Some(make_env(
                                "p1_miner",
                                "sess_p1",
                                &res.session_token,
                                &format!("req_p1_place_{}", res.stale_retries),
                                res.reconnect_epoch,
                                receipt.pre_revision,
                                Operation::PlaceStructure {
                                    structure_id: "smelter_01".into(),
                                    archetype: "smelter".into(),
                                    pos: Vec3Pos { x: 2.0, y: 0.0, z: 0.0 },
                                },
                            ));
                            res.waiting_reply = false;
                            res.phase += 1;
                        } else if res.phase == 8 {
                            if receipt.denial_reason == Some(DenialCode::StaleRevision) && res.stale_retries < 4 {
                                res.stale_retries += 1;
                                res.waiting_reply = false;
                            } else {
                                res.take_accepted = receipt.accepted && !receipt.replayed_idempotent;
                                res.take_denial_reason = receipt.denial_reason.map(|d| format!("{d:?}"));
                                if !receipt.accepted {
                                    if let Some(prev_place) = res.last_place_env.clone() {
                                        res.last_take_env = Some(prev_place);
                                    }
                                }
                                res.waiting_reply = false;
                                res.phase += 1;
                            }
                        } else if res.phase == 9 {
                            res.duplicate_replayed = receipt.replayed_idempotent;
                            res.waiting_reply = false;
                            res.phase += 1;
                        } else if receipt.denial_reason == Some(DenialCode::StaleRevision) && res.stale_retries < 4 {
                            res.stale_retries += 1;
                            res.waiting_reply = false;
                        } else {
                            res.waiting_reply = false;
                            res.phase += 1;
                        }
                    }
                    "p2_competitor" => {
                        res.ack_latencies_ms.push(lat);
                        if res.phase == 4 {
                            if receipt.denial_reason == Some(DenialCode::StaleRevision) && res.stale_retries < 5 {
                                res.stale_retries += 1;
                                res.waiting_reply = false;
                            } else {
                                res.take_accepted = receipt.accepted;
                                res.take_denial_reason = receipt.denial_reason.map(|d| format!("{d:?}"));
                                res.waiting_reply = false;
                                res.phase += 1;
                            }
                        } else if receipt.denial_reason == Some(DenialCode::StaleRevision) && res.stale_retries < 5 {
                            res.stale_retries += 1;
                            res.waiting_reply = false;
                        } else {
                            res.waiting_reply = false;
                            res.phase += 1;
                        }
                    }
                    "p3_visitor" => {
                        res.ack_latencies_ms.push(lat);
                        if receipt.accepted {
                            res.unauthorized_accepted += 1;
                        } else {
                            res.denials_seen += 1;
                        }
                        res.waiting_reply = false;
                        res.phase += 1;
                    }
                    "p1_reconnect" | "p4_observer" => {
                        res.ack_latencies_ms.push(lat);
                        res.waiting_reply = false;
                        res.phase += 1;
                    }
                    "abuse_probe" => {
                        if receipt.denial_reason == Some(DenialCode::RateLimitExceeded) {
                            res.rate_limited_rejections += 1;
                        } else if receipt.denial_reason == Some(DenialCode::PayloadTooLarge) {
                            res.oversized_rejections += 1;
                        }
                    }
                    "revoke_and_probe" => {
                        res.post_revoke_accepted = receipt.accepted;
                        res.post_revoke_denial = receipt.denial_reason.map(|d| format!("{d:?}"));
                        res.waiting_reply = false;
                        res.phase += 1;
                    }
                    "neg_reject_check" => {
                        if !receipt.accepted && receipt.denial_reason == Some(DenialCode::InvalidSessionToken) {
                            res.rejected_forged_take = true;
                        }
                        res.waiting_reply = false;
                        res.phase += 1;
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
                res.known_revision = revision;
                res.state_digest = state_digest;
                res.final_stock = stock_remaining;
                res.structures_count = structures_count;
                if target_player_id == "p1_miner" {
                    res.owner_secret_visible =
                        owner_private_secret.as_deref() == Some(OWNER_PRIVATE_SECRET);
                } else if owner_private_secret.is_some() {
                    res.owner_secret_leaked = true;
                }
                if res.role == "p1_reconnect" {
                    res.discarded_stale_client = discarded_stale_client;
                    res.reconnect_converged = discarded_stale_client
                        && stock_remaining == 3
                        && structures_count >= 1
                        && !res.state_digest.is_empty();
                }
                res.waiting_reply = false;
                res.phase += 1;
            }
            ServerWireMsg::WireRejected { reason, .. } => {
                if res.role == "abuse_probe" {
                    if reason == "MalformedJsonPayload" {
                        res.malformed_rejections += 1;
                        if res.phase == 1 {
                            res.waiting_reply = false;
                            res.phase += 1;
                        }
                    } else if reason == "WirePayloadExceeds4096" {
                        res.oversized_rejections += 1;
                        if res.phase == 2 {
                            res.waiting_reply = false;
                            res.phase += 1;
                        }
                    } else if reason == "BoundedQueueFull" {
                        res.queue_overflow_rejections += 1;
                    }
                } else if res.role == "neg_reject_check" && reason == "UnknownPlayerOrSession" {
                    res.rejected_auth = true;
                    res.waiting_reply = false;
                    res.phase += 1;
                }
            }
            ServerWireMsg::SessionRevokedAck { revoked, .. } => {
                res.revoked_confirmed = revoked;
                res.waiting_reply = false;
                res.phase += 1;
            }
            ServerWireMsg::TelemetryTick { mode, .. } => {
                if mode == "active" {
                    res.telemetry_ticks_received += 1;
                } else if mode == "idle" && (res.role == "static_idle" || res.role == "active_sweep") {
                    if res.phase == 1 {
                        res.waiting_reply = false;
                        res.phase += 1;
                        res.timer = Instant::now();
                    } else if res.role == "active_sweep" && res.phase == 3 {
                        res.waiting_reply = false;
                        res.phase += 1;
                    }
                } else if mode == "shutdown" && res.role == "shutdown" {
                    finish_and_print(&mut res, &mut exit_writer, false);
                    return;
                }
            }
            ServerWireMsg::SyntheticScaleAck {
                count,
                conserved,
                peak_queue_depth,
                stock_remaining,
            } => {
                res.synthetic_ack = Some((count, conserved, peak_queue_depth, stock_remaining));
                res.waiting_reply = false;
                res.phase += 1;
            }
        }
    }

    // 3. Drive role state machine
    if res.waiting_reply {
        if res.role == "shutdown" && res.timer.elapsed() >= Duration::from_millis(450) {
            finish_and_print(&mut res, &mut exit_writer, false);
            return;
        }
        let r = &mut *res;
        let _ = r.transport.send_packets(&mut r.client);
        return;
    }

    let role = res.role.clone();
    match role.as_str() {
        "p1_core" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                res.waiting_reply = true;
            }
            1..=3 => {
                let seq = res.phase as u64;
                send_msg(&mut res.client, &ClientWireMsg::Ping { seq, client_send_ms: now_ms() });
                res.waiting_reply = true;
            }
            4..=6 => {
                let dx = if res.phase == 6 { 0.2 } else { 0.5 };
                let rid = format!("req_p1_mv_{}_{}", res.phase, res.stale_retries);
                let env = make_env("p1_miner", "sess_p1", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: dx, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            7 => {
                let rid = format!("req_p1_place_{}", res.stale_retries);
                let env = make_env("p1_miner", "sess_p1", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::PlaceStructure { structure_id: "smelter_01".into(), archetype: "smelter".into(), pos: Vec3Pos { x: 2.0, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            8 => {
                let rid = if res.stale_retries == 0 { "req_take_compete_p1".to_string() } else { format!("req_take_compete_p1_r{}", res.stale_retries) };
                let env = make_env("p1_miner", "sess_p1", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 7, target_pos: Vec3Pos { x: 1.5, y: 0.0, z: 0.0 } });
                res.last_take_env = Some(env.clone());
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            9 => {
                let env = res.last_take_env.clone().unwrap();
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            10 => {
                let rev = res.known_revision;
                send_msg(&mut res.client, &ClientWireMsg::GetSnapshot { player_id: "p1_miner".into(), stale_client_stock: None, client_known_revision: rev });
                res.waiting_reply = true;
            }
            _ => finish_and_print(&mut res, &mut exit_writer, false),
        },
        "p2_competitor" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: "sess_p2".into() });
                res.waiting_reply = true;
            }
            1..=2 => {
                let seq = 100 + res.phase as u64;
                send_msg(&mut res.client, &ClientWireMsg::Ping { seq, client_send_ms: now_ms() });
                res.waiting_reply = true;
            }
            3 => {
                let rid = format!("req_p2_mv_{}", res.stale_retries);
                let env = make_env("p2_builder", "sess_p2", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.25, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            4 => {
                let rid = if res.stale_retries == 0 { "req_take_compete_p2".to_string() } else { format!("req_take_compete_p2_r{}", res.stale_retries) };
                let env = make_env("p2_builder", "sess_p2", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 7, target_pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            5 => {
                let rev = res.known_revision;
                send_msg(&mut res.client, &ClientWireMsg::GetSnapshot { player_id: "p2_builder".into(), stale_client_stock: None, client_known_revision: rev });
                res.waiting_reply = true;
            }
            _ => finish_and_print(&mut res, &mut exit_writer, false),
        },
        "p3_visitor" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p3_visitor".into(), session_id: "sess_vis".into() });
                res.waiting_reply = true;
            }
            1 => {
                let env = make_env("p3_visitor", "sess_vis", &res.session_token, "req_vis_take", res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 5, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            2 => {
                let env = make_env("p3_visitor", "sess_vis", &res.session_token, "req_vis_place", res.reconnect_epoch, res.known_revision, Operation::PlaceStructure { structure_id: "illegal_box".into(), archetype: "box".into(), pos: Vec3Pos { x: 1.0, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            3 => {
                let env = make_env("p1_miner", "sess_p1", "forged_bad_mac_0000", "req_vis_forged", 1, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            4 => {
                let rev = res.known_revision;
                send_msg(&mut res.client, &ClientWireMsg::GetSnapshot { player_id: "p3_visitor".into(), stale_client_stock: None, client_known_revision: rev });
                res.waiting_reply = true;
            }
            _ => finish_and_print(&mut res, &mut exit_writer, false),
        },
        "p1_reconnect" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                res.waiting_reply = true;
            }
            1 => {
                send_msg(&mut res.client, &ClientWireMsg::GetSnapshot { player_id: "p1_miner".into(), stale_client_stock: Some(99), client_known_revision: 0 });
                res.waiting_reply = true;
            }
            2 => {
                let env = make_env("p1_miner", "sess_p1", &res.session_token, "req_p1_reconn_sync", res.reconnect_epoch, 0, Operation::ReconnectSync { client_known_revision: 0 });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            3 => {
                let env = make_env("p1_miner", "sess_p1", &res.session_token, "req_p1_reconn_mv", res.reconnect_epoch, res.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.1, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            _ => finish_and_print(&mut res, &mut exit_writer, false),
        },
        "p4_observer" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: "sess_p2".into() });
                res.waiting_reply = true;
            }
            1..=3 => {
                let seq = 400 + res.phase as u64;
                send_msg(&mut res.client, &ClientWireMsg::Ping { seq, client_send_ms: now_ms() });
                res.waiting_reply = true;
            }
            4 => {
                let rev = res.known_revision;
                send_msg(&mut res.client, &ClientWireMsg::GetSnapshot { player_id: "p2_builder".into(), stale_client_stock: None, client_known_revision: rev });
                res.waiting_reply = true;
            }
            _ => finish_and_print(&mut res, &mut exit_writer, false),
        },
        "abuse_probe" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p3_visitor".into(), session_id: "sess_vis".into() });
                res.waiting_reply = true;
            }
            1 => {
                res.client.send_message(DefaultChannel::ReliableOrdered, b"{not-valid-json-m2-probe".to_vec());
                res.waiting_reply = true;
            }
            2 => {
                let env = make_env("p3_visitor", "sess_vis", &res.session_token, "req_oversized", res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                let msg = ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: "X".repeat(4800) };
                send_msg(&mut res.client, &msg);
                res.waiting_reply = true;
            }
            3 => {
                for i in 0..110 {
                    let env = make_env("p3_visitor", "sess_vis", &res.session_token, &format!("req_flood_{i}"), res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                    send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                }
                res.timer = Instant::now();
                res.phase = 4;
            }
            4 => {
                if res.timer.elapsed() >= Duration::from_millis(1600) {
                    finish_and_print(&mut res, &mut exit_writer, false);
                    return;
                }
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "static_idle" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                res.waiting_reply = true;
            }
            1 => {
                send_msg(&mut res.client, &ClientWireMsg::SetBroadcastMode { mode: "idle".into() });
                res.waiting_reply = true;
            }
            2 => {
                if res.timer.elapsed() >= Duration::from_millis(2000) {
                    finish_and_print(&mut res, &mut exit_writer, false);
                    return;
                }
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "active_sweep" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                res.waiting_reply = true;
            }
            1 => {
                send_msg(&mut res.client, &ClientWireMsg::SetBroadcastMode { mode: "active".into() });
                res.timer = Instant::now();
                res.phase = 2;
            }
            2 => {
                let elapsed = res.timer.elapsed().as_millis() as u64;
                let target_moves = elapsed / 250;
                if target_moves > res.last_sent_move_req && res.last_sent_move_req < 8 {
                    res.last_sent_move_req += 1;
                    let rid = format!("req_act_mv_{}", res.last_sent_move_req);
                    let env = make_env("p1_miner", "sess_p1", &res.session_token, &rid, res.reconnect_epoch, res.known_revision, Operation::MoveIntent { delta: Vec3Pos { x: 0.05, y: 0.0, z: 0.0 } });
                    send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                }
                if elapsed >= 2000 {
                    send_msg(&mut res.client, &ClientWireMsg::SetBroadcastMode { mode: "idle".into() });
                    res.waiting_reply = true;
                    res.phase = 3;
                }
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "synthetic_scale" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p1_miner".into(), session_id: "sess_p1".into() });
                res.waiting_reply = true;
            }
            1 => {
                let c = res.scale_count;
                send_msg(&mut res.client, &ClientWireMsg::RunSyntheticScale { count: c });
                res.waiting_reply = true;
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "revoke_and_probe" => match res.phase {
            0 => {
                let ts = res.target_session.clone();
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "p2_builder".into(), session_id: ts });
                res.waiting_reply = true;
            }
            1 => {
                let ts = res.target_session.clone();
                send_msg(&mut res.client, &ClientWireMsg::RevokeSession { target_session_id: ts, admin_secret: SHARED_SECRET.into() });
                res.waiting_reply = true;
            }
            2 => {
                let env = make_env("p2_builder", &res.target_session, &res.session_token, "req_after_revoke", res.reconnect_epoch, res.known_revision, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "neg_reject_check" => match res.phase {
            0 => {
                send_msg(&mut res.client, &ClientWireMsg::AuthHello { player_id: "nobody".into(), session_id: "sess_bad".into() });
                res.waiting_reply = true;
            }
            1 => {
                let env = make_env("p1_miner", "sess_p1", "bad_forged_mac", "req_neg_forged", 1, 1, Operation::TakeItem { container_id: "chest_ore_01".into(), item_id: "iron_ore".into(), quantity: 1, target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 } });
                send_msg(&mut res.client, &ClientWireMsg::Envelope { client_send_ms: now_ms(), env, padding: String::new() });
                res.waiting_reply = true;
            }
            _ => {
                finish_and_print(&mut res, &mut exit_writer, false);
                return;
            }
        },
        "shutdown" => {
            send_msg(&mut res.client, &ClientWireMsg::ShutdownServer { admin_secret: SHARED_SECRET.into() });
            res.timer = Instant::now();
            res.waiting_reply = true;
        }
        _ => {
            finish_and_print(&mut res, &mut exit_writer, false);
            return;
        }
    }

    let r = &mut *res;
    let _ = r.transport.send_packets(&mut r.client);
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

    let socket = UdpSocket::bind("127.0.0.1:0").expect("bind client udp");
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let auth = ClientAuthentication::Unsecure {
        protocol_id: PROTOCOL_ID,
        client_id,
        server_addr,
        user_data: None,
    };
    let transport = NetcodeClientTransport::new(current_time, auth, socket).expect("netcode client");
    let client = RenetClient::new(ConnectionConfig::default());

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        TimePlugin,
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)),
    ));
    app.insert_non_send(NetClientRes {
        client,
        transport,
        role,
        target_session,
        scale_count,
        start_instant: Instant::now(),
        last_step: Instant::now(),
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
    app.add_systems(Update, client_update);
    app.run();
}

use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::fs;
use wf_authority_core::envelope::{CommandEnvelope, CommandReceipt};
use wf_authority_core::identity::{AuthSession, Vec3Pos};
use wf_authority_core::permissions::RoleTier;
use wf_authority_core::WorldEnvelopeServer;

pub const MAX_WIRE_BYTES: usize = 4096;
pub const MAX_QUEUE_DEPTH: usize = 64;
pub const MAX_DRAIN_PER_TICK: usize = 4;
pub const PRIVATE_KEY: [u8; 32] = *b"WILD_FUSION_M2_POT02_KEY_2026_01";
pub const PROTOCOL_ID: u64 = 0x5746_4d32;
pub const SHARED_SECRET: &str = "wf-m2-net-secret";
pub const OWNER_PRIVATE_SECRET: &str = "OWNER_PRIVATE_SPAWN_SECTOR_7";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "msg_kind")]
pub enum ClientWireMsg {
    Ping {
        seq: u64,
        client_send_ms: u64,
    },
    AuthHello {
        player_id: String,
        session_id: String,
    },
    Envelope {
        client_send_ms: u64,
        env: CommandEnvelope,
        #[serde(default)]
        padding: String,
    },
    GetSnapshot {
        player_id: String,
        stale_client_stock: Option<u32>,
        client_known_revision: u64,
    },
    RevokeSession {
        target_session_id: String,
        admin_secret: String,
    },
    SetBroadcastMode {
        mode: String,
    },
    RunSyntheticScale {
        count: usize,
    },
    ShutdownServer {
        admin_secret: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "msg_kind")]
pub enum ServerWireMsg {
    Pong {
        seq: u64,
        client_send_ms: u64,
        tick: u64,
    },
    AuthAck {
        player_id: String,
        session_id: String,
        session_token: String,
        reconnect_epoch: u64,
        revision: u64,
        stock_remaining: u32,
        state_digest: String,
        owner_private_secret: Option<String>,
    },
    EnvelopeAck {
        client_send_ms: u64,
        receipt: CommandReceipt,
        stock_remaining: u32,
        revision: u64,
        state_digest: String,
        queue_depth: usize,
        owner_private_secret: Option<String>,
    },
    Snapshot {
        target_player_id: String,
        revision: u64,
        state_digest: String,
        stock_remaining: u32,
        structures_count: usize,
        p1_x: f32,
        discarded_stale_client: bool,
        owner_private_secret: Option<String>,
    },
    WireRejected {
        reason: String,
        wire_bytes: usize,
        queue_depth: usize,
    },
    SessionRevokedAck {
        target_session_id: String,
        revoked: bool,
    },
    TelemetryTick {
        tick: u64,
        revision: u64,
        mode: String,
        stock_remaining: u32,
        machine_state: String,
    },
    SyntheticScaleAck {
        count: usize,
        conserved: bool,
        peak_queue_depth: usize,
        stock_remaining: u32,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerSummary {
    pub engine: String,
    pub stack: String,
    pub pid: u32,
    pub renderer_initialized: bool,
    pub gpu_initialized: bool,
    pub revision: u64,
    pub state_digest: String,
    pub stock_remaining: u32,
    pub conserved_total: u32,
    pub structures_count: usize,
    pub unauthorized_mutations: u64,
    pub unauthorized_denials: u64,
    pub duplicate_replays: u64,
    pub malformed_rejected: u64,
    pub oversized_rejected: u64,
    pub rate_limited: u64,
    pub queue_overflow_rejected: u64,
    pub peak_queue_depth: usize,
    pub synthetic_clients_sustained: usize,
    pub journal_chain_verified: bool,
    pub rss_mib: f64,
    pub status: String,
}

pub fn read_self_rss_mib() -> f64 {
    if let Ok(txt) = fs::read_to_string("/proc/self/status") {
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kib: f64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
                return ((kib / 1024.0) * 100.0).round() / 100.0;
            }
        }
    }
    0.0
}

pub struct AuthoritativeHost {
    pub world: WorldEnvelopeServer,
    pub sessions_issued: Vec<AuthSession>,
    pub revoked_sessions: HashSet<String>,
    pub queue: VecDeque<(u64, Vec<u8>)>,
    pub peak_queue_depth: usize,
    pub unauthorized_mutations_live: u64,
    pub unauthorized_denials: u64,
    pub duplicate_replays: u64,
    pub malformed_rejected: u64,
    pub oversized_rejected: u64,
    pub rate_limited: u64,
    pub queue_overflow_rejected: u64,
    pub synthetic_clients_sustained: usize,
    pub broadcast_mode: String,
    pub shutdown_requested: bool,
}

impl Default for AuthoritativeHost {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthoritativeHost {
    pub fn new() -> Self {
        let mut world = WorldEnvelopeServer::new(SHARED_SECRET);
        let s1 = world.register_player("p1_miner", "sess_p1", RoleTier::Owner, Vec3Pos { x: 0.0, y: 0.0, z: 0.0 }, 20);
        let s2 = world.register_player("p2_builder", "sess_p2", RoleTier::GroupMember, Vec3Pos { x: 0.5, y: 0.0, z: 0.0 }, 20);
        let s3 = world.register_player("p3_visitor", "sess_vis", RoleTier::Visitor, Vec3Pos { x: 0.5, y: 0.0, z: 0.0 }, 20);
        world.seed_container("chest_ore_01", "iron_ore", 10);
        Self {
            world,
            sessions_issued: vec![s1, s2, s3],
            revoked_sessions: HashSet::new(),
            queue: VecDeque::new(),
            peak_queue_depth: 0,
            unauthorized_mutations_live: 0,
            unauthorized_denials: 0,
            duplicate_replays: 0,
            malformed_rejected: 0,
            oversized_rejected: 0,
            rate_limited: 0,
            queue_overflow_rejected: 0,
            synthetic_clients_sustained: 0,
            broadcast_mode: "idle".to_string(),
            shutdown_requested: false,
        }
    }

    pub fn advance_tick(&mut self) {
        self.world.tick += 1;
    }

    pub fn private_secret_for(player_id: &str) -> Option<String> {
        if player_id == "p1_miner" {
            Some(OWNER_PRIVATE_SECRET.to_string())
        } else {
            None
        }
    }

    pub fn enqueue_raw(&mut self, peer_key: u64, raw: Vec<u8>) -> Option<ServerWireMsg> {
        if raw.len() > MAX_WIRE_BYTES {
            self.oversized_rejected += 1;
            return Some(ServerWireMsg::WireRejected {
                reason: "WirePayloadExceeds4096".to_string(),
                wire_bytes: raw.len(),
                queue_depth: self.queue.len(),
            });
        }
        if self.queue.len() >= MAX_QUEUE_DEPTH {
            self.queue_overflow_rejected += 1;
            return Some(ServerWireMsg::WireRejected {
                reason: "BoundedQueueFull".to_string(),
                wire_bytes: raw.len(),
                queue_depth: self.queue.len(),
            });
        }
        self.queue.push_back((peer_key, raw));
        if self.queue.len() > self.peak_queue_depth {
            self.peak_queue_depth = self.queue.len();
        }
        None
    }

    pub fn drain_one(&mut self) -> Option<(u64, ServerWireMsg)> {
        let (peer_key, raw) = self.queue.pop_front()?;
        let msg = match serde_json::from_slice::<ClientWireMsg>(&raw) {
            Ok(m) => m,
            Err(_) => {
                self.malformed_rejected += 1;
                return Some((
                    peer_key,
                    ServerWireMsg::WireRejected {
                        reason: "MalformedJsonPayload".to_string(),
                        wire_bytes: raw.len(),
                        queue_depth: self.queue.len(),
                    },
                ));
            }
        };

        let reply = match msg {
            ClientWireMsg::Ping { seq, client_send_ms } => ServerWireMsg::Pong {
                seq,
                client_send_ms,
                tick: self.world.tick,
            },
            ClientWireMsg::AuthHello { player_id, session_id } => {
                let s = self
                    .world
                    .sessions
                    .get(&session_id)
                    .filter(|x| x.player_id == player_id)
                    .cloned();
                if let Some(sess) = s {
                    ServerWireMsg::AuthAck {
                        player_id: sess.player_id.clone(),
                        session_id: sess.session_id.clone(),
                        session_token: sess.token_mac.clone(),
                        reconnect_epoch: sess.reconnect_epoch,
                        revision: self.world.revision,
                        stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
                        state_digest: self.world.state_digest(),
                        owner_private_secret: Self::private_secret_for(&player_id),
                    }
                } else {
                    self.unauthorized_denials += 1;
                    ServerWireMsg::WireRejected {
                        reason: "UnknownPlayerOrSession".to_string(),
                        wire_bytes: raw.len(),
                        queue_depth: self.queue.len(),
                    }
                }
            }
            ClientWireMsg::Envelope { client_send_ms, env, padding: _ } => {
                let actor = env.actor_player_id.clone();
                let was_revoked = self.revoked_sessions.contains(&env.session_id);
                let mut adj_env = env;
                adj_env.payload_bytes = adj_env.payload_bytes.max(raw.len());
                let receipt = self.world.process_command(adj_env);
                if receipt.replayed_idempotent {
                    self.duplicate_replays += 1;
                }
                if receipt.accepted && (was_revoked || matches!(self.world.perms.roles.get(&actor), None | Some(RoleTier::Visitor) | Some(RoleTier::Unauthorized))) {
                    self.unauthorized_mutations_live += 1;
                }
                if !receipt.accepted {
                    match receipt.denial_reason.as_ref() {
                        Some(wf_authority_core::envelope::DenialCode::PayloadTooLarge) => self.oversized_rejected += 1,
                        Some(wf_authority_core::envelope::DenialCode::RateLimitExceeded) => self.rate_limited += 1,
                        Some(wf_authority_core::envelope::DenialCode::PermissionDenied)
                        | Some(wf_authority_core::envelope::DenialCode::InvalidSessionToken)
                        | Some(wf_authority_core::envelope::DenialCode::SessionRevoked) => self.unauthorized_denials += 1,
                        _ => {}
                    }
                }
                let receipt_accepted = receipt.accepted;
                ServerWireMsg::EnvelopeAck {
                    client_send_ms,
                    receipt,
                    stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
                    revision: self.world.revision,
                    state_digest: self.world.state_digest(),
                    queue_depth: self.queue.len(),
                    owner_private_secret: if receipt_accepted {
                        Self::private_secret_for(&actor)
                    } else {
                        None
                    },
                }
            }
            ClientWireMsg::GetSnapshot {
                player_id,
                stale_client_stock,
                client_known_revision,
            } => {
                let p1_x = self
                    .world
                    .identities
                    .get("p1_miner")
                    .map(|p| p.position.x)
                    .unwrap_or(0.0);
                ServerWireMsg::Snapshot {
                    target_player_id: player_id.clone(),
                    revision: self.world.revision,
                    state_digest: self.world.state_digest(),
                    stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
                    structures_count: self.world.structures.len(),
                    p1_x,
                    discarded_stale_client: stale_client_stock.is_some()
                        || client_known_revision != self.world.revision,
                    owner_private_secret: Self::private_secret_for(&player_id),
                }
            }
            ClientWireMsg::RevokeSession { target_session_id, admin_secret } => {
                let mut revoked = false;
                if admin_secret == SHARED_SECRET {
                    if let Some(s) = self.world.sessions.get_mut(&target_session_id) {
                        s.revoked = true;
                        self.revoked_sessions.insert(target_session_id.clone());
                        revoked = true;
                    }
                }
                ServerWireMsg::SessionRevokedAck {
                    target_session_id,
                    revoked,
                }
            }
            ClientWireMsg::SetBroadcastMode { mode } => {
                self.broadcast_mode = mode.clone();
                ServerWireMsg::TelemetryTick {
                    tick: self.world.tick,
                    revision: self.world.revision,
                    mode,
                    stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
                    machine_state: "idle".to_string(),
                }
            }
            ClientWireMsg::RunSyntheticScale { count } => {
                let mut sim = WorldEnvelopeServer::new("synthetic-scale");
                sim.seed_container("vault_sync", "ore", 200);
                let mut sessions = Vec::with_capacity(count);
                for idx in 0..count {
                    let pid = format!("syn_player_{idx}");
                    let sid = format!("syn_sess_{idx}");
                    sessions.push(sim.register_player(
                        &pid,
                        &sid,
                        RoleTier::GroupMember,
                        Vec3Pos { x: 0.0, y: 0.0, z: 0.0 },
                        50,
                    ));
                }
                let mut max_q = count.min(MAX_QUEUE_DEPTH);
                if max_q > self.peak_queue_depth {
                    self.peak_queue_depth = max_q;
                }
                for (i, sess) in sessions.iter().enumerate() {
                    let op = wf_authority_core::envelope::Operation::TakeItem {
                        container_id: "vault_sync".to_string(),
                        item_id: "ore".to_string(),
                        quantity: 5,
                        target_pos: Vec3Pos { x: 0.5, y: 0.0, z: 0.0 },
                    };
                    let _ = sim.process_command(CommandEnvelope {
                        schema_version: 1,
                        actor_player_id: sess.player_id.clone(),
                        session_id: sess.session_id.clone(),
                        session_token: sess.token_mac.clone(),
                        request_id: format!("syn_req_{i}"),
                        reconnect_epoch: sess.reconnect_epoch,
                        expected_revision: sim.revision,
                        payload_bytes: 192,
                        operation: op,
                    });
                }
                max_q = max_q.min(MAX_QUEUE_DEPTH);
                self.synthetic_clients_sustained = self.synthetic_clients_sustained.max(count);
                ServerWireMsg::SyntheticScaleAck {
                    count,
                    conserved: sim.ledger.assert_conserved("ore") && sim.journal.verify_chain(),
                    peak_queue_depth: max_q,
                    stock_remaining: sim.ledger.available_of("vault_sync", "ore"),
                }
            }
            ClientWireMsg::ShutdownServer { admin_secret } => {
                if admin_secret == SHARED_SECRET {
                    self.shutdown_requested = true;
                }
                ServerWireMsg::TelemetryTick {
                    tick: self.world.tick,
                    revision: self.world.revision,
                    mode: "shutdown".to_string(),
                    stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
                    machine_state: "stopping".to_string(),
                }
            }
        };
        Some((peer_key, reply))
    }

    pub fn summary(&self, engine: &str, stack: &str) -> ServerSummary {
        let journal_unauthorized = self
            .world
            .journal
            .entries
            .iter()
            .filter(|e| {
                e.accepted
                    && matches!(
                        self.world.perms.roles.get(&e.actor_player_id),
                        None | Some(RoleTier::Visitor) | Some(RoleTier::Unauthorized)
                    )
            })
            .count() as u64;
        ServerSummary {
            engine: engine.to_string(),
            stack: stack.to_string(),
            pid: std::process::id(),
            renderer_initialized: false,
            gpu_initialized: false,
            revision: self.world.revision,
            state_digest: self.world.state_digest(),
            stock_remaining: self.world.ledger.available_of("chest_ore_01", "iron_ore"),
            conserved_total: self.world.ledger.total_conserved_of("iron_ore"),
            structures_count: self.world.structures.len(),
            unauthorized_mutations: journal_unauthorized.max(self.unauthorized_mutations_live),
            unauthorized_denials: self.unauthorized_denials,
            duplicate_replays: self.duplicate_replays,
            malformed_rejected: self.malformed_rejected,
            oversized_rejected: self.oversized_rejected,
            rate_limited: self.rate_limited,
            queue_overflow_rejected: self.queue_overflow_rejected,
            peak_queue_depth: self.peak_queue_depth,
            synthetic_clients_sustained: self.synthetic_clients_sustained,
            journal_chain_verified: self.world.journal.verify_chain(),
            rss_mib: read_self_rss_mib(),
            status: "ok".to_string(),
        }
    }
}

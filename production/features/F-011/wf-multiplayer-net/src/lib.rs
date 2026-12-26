use bevy_app::App;
use core::time::Duration;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use wf_multiplayer_core::{ActionReceipt, M6ClientRequest};

pub const M6_PROTOCOL_ID: u64 = 0x5746_4d36_0011;
pub const M6_PRIVATE_KEY: [u8; 32] = [0x42u8; 32];

pub struct M6ReliableChannel;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct M6WireFrame(pub Vec<u8>);

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "msg", rename_all = "snake_case")]
pub enum ClientNetMsg {
    Auth {
        player_id: String,
        session_id: String,
        bump_reconnect: bool,
        sent_ms: u64,
    },
    SubmitAction {
        request: M6ClientRequest,
        sent_ms: u64,
    },
    QuerySnapshot {
        sent_ms: u64,
    },
    RequestShutdown,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "msg", rename_all = "snake_case")]
pub enum ServerNetMsg {
    AuthAck {
        player_id: String,
        session_id: String,
        session_token: String,
        reconnect_epoch: u64,
        revision: u64,
        world_sha256: String,
        sent_ms: u64,
    },
    AuthDenied {
        reason: String,
        sent_ms: u64,
    },
    ActionAck {
        receipt: ActionReceipt,
        smelter_ingots: u64,
        structures_count: usize,
        sent_ms: u64,
    },
    SnapshotAck {
        revision: u64,
        world_sha256: String,
        populated_domains: usize,
        structures_count: usize,
        smelter_status: String,
        smelter_ingots: u64,
        alpha_iron_ore: u64,
        gamma_wood: u64,
        conserved: bool,
        sent_ms: u64,
    },
    ShutdownAck,
}

pub fn register_m6_protocol(app: &mut App) {
    app.add_channel::<M6ReliableChannel>(ChannelSettings {
        mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
        send_frequency: Duration::from_millis(2),
        priority: 1.0,
        ..Default::default()
    })
    .add_direction(NetworkDirection::Bidirectional);

    app.register_message::<M6WireFrame>()
        .add_direction(NetworkDirection::Bidirectional);
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

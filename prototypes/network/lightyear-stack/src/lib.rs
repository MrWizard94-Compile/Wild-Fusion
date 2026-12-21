use bevy_app::App;
use core::time::Duration;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct M2ReliableChannel;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WireFrame(pub Vec<u8>);

pub fn register_protocol(app: &mut App) {
    app.add_channel::<M2ReliableChannel>(ChannelSettings {
        mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
        send_frequency: Duration::from_millis(2),
        priority: 1.0,
        ..Default::default()
    })
    .add_direction(NetworkDirection::Bidirectional);

    app.register_message::<WireFrame>()
        .add_direction(NetworkDirection::Bidirectional);
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    JobComplete,
    BeltTransfer,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ScheduledEvent {
    pub tick_ms: u64,
    pub seq: u64,
    pub machine_id: String,
    pub op_id: String,
    pub event_rev: u64,
    pub kind: EventKind,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct EventScheduler {
    next_seq: u64,
    queue: BinaryHeap<Reverse<ScheduledEvent>>,
}

impl EventScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn schedule(
        &mut self,
        tick_ms: u64,
        machine_id: impl Into<String>,
        op_id: impl Into<String>,
        event_rev: u64,
        kind: EventKind,
    ) -> ScheduledEvent {
        self.next_seq = self.next_seq.saturating_add(1);
        let ev = ScheduledEvent {
            tick_ms,
            seq: self.next_seq,
            machine_id: machine_id.into(),
            op_id: op_id.into(),
            event_rev,
            kind,
        };
        self.queue.push(Reverse(ev.clone()));
        ev
    }

    pub fn push_raw(&mut self, ev: ScheduledEvent) {
        self.queue.push(Reverse(ev));
    }

    pub fn pop_ready(&mut self, up_to_tick_ms: u64) -> Option<ScheduledEvent> {
        match self.queue.peek() {
            Some(Reverse(ev)) if ev.tick_ms <= up_to_tick_ms => self.queue.pop().map(|r| r.0),
            _ => None,
        }
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

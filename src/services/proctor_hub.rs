use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

use laravel::str::Uuid;
use serde::Serialize;
use tokio::sync::broadcast;

const MAX_RECENT_ALERTS: usize = 35;

#[derive(Clone, Debug, Serialize)]
pub struct ProctorEvent {
    pub kind: String,
    pub schedule_id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_name: Option<String>,
    pub exam_number: Option<String>,
    pub message: String,
    pub severity: String,
    pub timestamp: String,
}

impl ProctorEvent {
    pub fn now_label() -> String {
        use laravel::time::Dates;
        laravel::now().format("%H:%M:%S")
    }
}

pub struct ProctorHub {
    channels: Mutex<HashMap<Uuid, broadcast::Sender<ProctorEvent>>>,
    alerts: Mutex<HashMap<Uuid, VecDeque<ProctorEvent>>>,
}

static GLOBAL_HUB: OnceLock<ProctorHub> = OnceLock::new();

pub fn proctor_hub() -> &'static ProctorHub {
    GLOBAL_HUB.get_or_init(|| ProctorHub {
        channels: Mutex::new(HashMap::new()),
        alerts: Mutex::new(HashMap::new()),
    })
}

impl ProctorHub {
    fn channel_for(&self, schedule_id: Uuid) -> broadcast::Sender<ProctorEvent> {
        let mut guard = self.channels.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .entry(schedule_id)
            .or_insert_with(|| broadcast::channel(128).0)
            .clone()
    }

    pub fn subscribe(&self, schedule_id: Uuid) -> broadcast::Receiver<ProctorEvent> {
        self.channel_for(schedule_id).subscribe()
    }

    pub fn publish(&self, event: ProctorEvent) {
        let should_store_alert = event.kind != "heartbeat" && event.kind != "progress";
        if should_store_alert {
            let mut alerts_guard = self.alerts.lock().unwrap_or_else(|e| e.into_inner());
            let feed = alerts_guard.entry(event.schedule_id).or_default();
            feed.push_front(event.clone());
            while feed.len() > MAX_RECENT_ALERTS {
                feed.pop_back();
            }
        }

        let sender = self.channel_for(event.schedule_id);
        let _ = sender.send(event);
    }

    pub fn recent_alerts(&self, schedule_id: Uuid) -> Vec<ProctorEvent> {
        let guard = self.alerts.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .get(&schedule_id)
            .map(|q| q.iter().cloned().collect())
            .unwrap_or_default()
    }
}

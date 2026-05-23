use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::{
    sync::mpsc,
    time::{Instant, interval},
};

use crate::{
    engine::{BoaEngine, StrudelEngine},
    osc::OscBridge,
};

const TICK_MS: u64 = 50;
const LOOKAHEAD_MS: u64 = 100;

#[derive(Debug)]
pub enum SchedulerCommand {
    UpdateCode(String),
}

#[derive(Debug, Clone, Default)]
pub struct SchedulerStatus {
    pub compiled: bool,
    pub last_error: Option<String>,
    pub last_tick_ms: u128,
}

pub fn spawn_scheduler(
    mut rx: mpsc::UnboundedReceiver<SchedulerCommand>,
    status: Arc<Mutex<SchedulerStatus>>,
) {
    tokio::spawn(async move {
        let mut engine = BoaEngine::new();
        let target: SocketAddr = "127.0.0.1:57120".parse().expect("valid default OSC target");
        let osc = OscBridge::new(target).ok();

        let mut tick = interval(Duration::from_millis(TICK_MS));
        loop {
            tokio::select! {
                Some(cmd) = rx.recv() => {
                    match cmd {
                        SchedulerCommand::UpdateCode(code) => {
                            let mut lock = status.lock().expect("scheduler status mutex poisoned");
                            match engine.compile(&code) {
                                Ok(()) => {
                                    lock.compiled = true;
                                    lock.last_error = None;
                                }
                                Err(err) => {
                                    lock.compiled = false;
                                    lock.last_error = Some(err);
                                }
                            }
                        }
                    }
                }
                _ = tick.tick() => {
                    let start = Instant::now();
                    let haps = engine.query_haps(Duration::from_millis(LOOKAHEAD_MS));
                    match haps {
                        Ok(events) => {
                            if let Some(bridge) = &osc {
                                for hap in events {
                                    let _ = bridge.send_hap(&hap);
                                }
                            }
                            let mut lock = status.lock().expect("scheduler status mutex poisoned");
                            lock.last_tick_ms = start.elapsed().as_millis();
                        }
                        Err(err) => {
                            let mut lock = status.lock().expect("scheduler status mutex poisoned");
                            lock.last_error = Some(err);
                            lock.compiled = false;
                            lock.last_tick_ms = start.elapsed().as_millis();
                        }
                    }
                }
            }
        }
    });
}

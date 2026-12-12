use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use crossbeam_channel::{Sender, unbounded};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use super::espn::EspnClient;
use super::model::{DEFAULT_LEAGUES, Sport, SportMatch};

#[derive(Debug, Clone)]
pub enum PollerCommand {
    RefreshNow,
    SetIntervalSecs(u64),
    SetFilters {
        sports: Vec<Sport>,
        leagues: Vec<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SportsSnapshot {
    pub matches: Vec<SportMatch>,
    pub updated_at: String,
    pub status_note: Option<String>,
}

impl Default for SportsSnapshot {
    fn default() -> Self {
        Self {
            matches: Vec::new(),
            updated_at: "--:--:--".to_string(),
            status_note: Some("Connecting to Live API...".to_string()),
        }
    }
}

pub struct SportsPoller {
    cmd_tx: Sender<PollerCommand>,
    latest: Arc<Mutex<SportsSnapshot>>,
}

impl SportsPoller {
    pub fn start(
        interval_secs: u64,
        enabled_sports: Vec<Sport>,
        enabled_leagues: Vec<String>,
        app_handle: AppHandle,
    ) -> Self {
        let (cmd_tx, cmd_rx) = unbounded::<PollerCommand>();
        let latest = Arc::new(Mutex::new(SportsSnapshot::default()));
        let latest_clone = Arc::clone(&latest);

        thread::Builder::new()
            .name("notch-score-live-poller".to_string())
            .spawn(move || {
                let client = EspnClient::new();
                let mut interval = Duration::from_secs(interval_secs.max(10));
                let mut sports = enabled_sports;
                let mut leagues = enabled_leagues;

                let publish = |snap: SportsSnapshot| {
                    if let Ok(mut guard) = latest_clone.lock() {
                        *guard = snap.clone();
                    }
                    let _ = app_handle.emit("sports-update", snap);
                };

                publish(fetch_live_snapshot(&client, &sports, &leagues));
                let mut last_fetch = Instant::now();

                loop {
                    let wait_dur = interval
                        .checked_sub(last_fetch.elapsed())
                        .unwrap_or(Duration::from_millis(200));

                    match cmd_rx.recv_timeout(wait_dur) {
                        Ok(PollerCommand::RefreshNow) => {
                            publish(fetch_live_snapshot(&client, &sports, &leagues));
                            last_fetch = Instant::now();
                        }
                        Ok(PollerCommand::SetIntervalSecs(secs)) => {
                            interval = Duration::from_secs(secs.max(10));
                        }
                        Ok(PollerCommand::SetFilters {
                            sports: new_sports,
                            leagues: new_leagues,
                        }) => {
                            sports = new_sports;
                            leagues = new_leagues;
                            publish(fetch_live_snapshot(&client, &sports, &leagues));
                            last_fetch = Instant::now();
                        }
                        Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                            publish(fetch_live_snapshot(&client, &sports, &leagues));
                            last_fetch = Instant::now();
                        }
                    }
                }
            })
            .expect("failed to spawn live poller thread");

        Self { cmd_tx, latest }
    }

    pub fn send(&self, cmd: PollerCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn snapshot(&self) -> SportsSnapshot {
        self.latest
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

fn fetch_live_snapshot(
    client: &EspnClient,
    enabled_sports: &[Sport],
    enabled_leagues: &[String],
) -> SportsSnapshot {
    let now_str = Local::now().format("%H:%M:%S").to_string();
    let mut all_matches = Vec::new();
    let mut errors = 0usize;

    for league in DEFAULT_LEAGUES {
        if !enabled_sports.contains(&league.sport) {
            continue;
        }
        if !enabled_leagues.iter().any(|id| id == league.id) {
            continue;
        }
        match client.fetch_league(league) {
            Ok(mut list) => all_matches.append(&mut list),
            Err(_) => errors += 1,
        }
    }

    // Strictly active ongoing events only (exclude TBD / Upcoming / Finished)
    all_matches.retain(|m| {
        m.status.is_active()
            && !m.home.name.eq_ignore_ascii_case("TBD")
            && !m.away.name.eq_ignore_ascii_case("TBD")
    });
    all_matches.sort_by_key(|m| m.status.sort_rank());

    let status_note = if all_matches.is_empty() && errors > 0 {
        Some("Offline · Unable to reach Live API".to_string())
    } else if errors > 0 {
        Some(format!("Live · {} league(s) unavailable", errors))
    } else {
        None
    };

    SportsSnapshot {
        matches: all_matches,
        updated_at: now_str,
        status_note,
    }
}

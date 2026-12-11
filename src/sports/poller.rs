use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use crossbeam_channel::{Receiver, Sender, unbounded};
use serde::{Deserialize, Serialize};

use super::demo::build_demo_matches;
use super::espn::EspnClient;
use super::model::{DEFAULT_LEAGUES, Sport, SportMatch};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataSourceMode {
    LiveApi,
    Demo,
}

#[derive(Debug, Clone)]
pub enum PollerCommand {
    RefreshNow,
    SetMode(DataSourceMode),
    SetIntervalSecs(u64),
    SetEnabledSports(Vec<Sport>),
    Shutdown,
}

#[derive(Debug, Clone)]
pub struct PollerUpdate {
    pub matches: Vec<SportMatch>,
    pub updated_at: String,
    pub is_demo_fallback: bool,
    pub status_note: Option<String>,
}

pub struct SportsPoller {
    cmd_tx: Sender<PollerCommand>,
    update_rx: Receiver<PollerUpdate>,
}

impl SportsPoller {
    pub fn start(
        initial_mode: DataSourceMode,
        interval_secs: u64,
        enabled_sports: Vec<Sport>,
        ctx: egui::Context,
    ) -> Self {
        let (cmd_tx, cmd_rx) = unbounded::<PollerCommand>();
        let (update_tx, update_rx) = unbounded::<PollerUpdate>();

        thread::Builder::new()
            .name("notch-score-poller".to_string())
            .spawn(move || {
                let client = EspnClient::new();
                let mut mode = initial_mode;
                let mut interval = Duration::from_secs(interval_secs.max(10));
                let mut sports = enabled_sports;
                let mut demo_tick: u64 = 0;

                // Perform immediate initial fetch
                let initial = fetch_snapshot(&client, mode, &sports, demo_tick);
                let _ = update_tx.send(initial);
                ctx.request_repaint();

                let mut last_fetch = Instant::now();

                loop {
                    let wait_dur = match mode {
                        DataSourceMode::Demo => Duration::from_secs(2),
                        DataSourceMode::LiveApi => interval
                            .checked_sub(last_fetch.elapsed())
                            .unwrap_or(Duration::from_millis(200)),
                    };

                    match cmd_rx.recv_timeout(wait_dur) {
                        Ok(PollerCommand::RefreshNow) => {
                            if mode == DataSourceMode::Demo {
                                demo_tick = demo_tick.wrapping_add(1);
                            }
                            let snap = fetch_snapshot(&client, mode, &sports, demo_tick);
                            let _ = update_tx.send(snap);
                            ctx.request_repaint();
                            last_fetch = Instant::now();
                        }
                        Ok(PollerCommand::SetMode(new_mode)) => {
                            mode = new_mode;
                            let snap = fetch_snapshot(&client, mode, &sports, demo_tick);
                            let _ = update_tx.send(snap);
                            ctx.request_repaint();
                            last_fetch = Instant::now();
                        }
                        Ok(PollerCommand::SetIntervalSecs(secs)) => {
                            interval = Duration::from_secs(secs.max(10));
                        }
                        Ok(PollerCommand::SetEnabledSports(new_sports)) => {
                            sports = new_sports;
                            let snap = fetch_snapshot(&client, mode, &sports, demo_tick);
                            let _ = update_tx.send(snap);
                            ctx.request_repaint();
                            last_fetch = Instant::now();
                        }
                        Ok(PollerCommand::Shutdown) | Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                            break;
                        }
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                            if mode == DataSourceMode::Demo {
                                demo_tick = demo_tick.wrapping_add(1);
                            }
                            let snap = fetch_snapshot(&client, mode, &sports, demo_tick);
                            let _ = update_tx.send(snap);
                            ctx.request_repaint();
                            last_fetch = Instant::now();
                        }
                    }
                }
            })
            .expect("failed to spawn sports poller thread");

        Self { cmd_tx, update_rx }
    }

    pub fn send(&self, cmd: PollerCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn poll_latest(&self) -> Option<PollerUpdate> {
        let mut latest = None;
        while let Ok(u) = self.update_rx.try_recv() {
            latest = Some(u);
        }
        latest
    }
}

fn fetch_snapshot(
    client: &EspnClient,
    mode: DataSourceMode,
    enabled_sports: &[Sport],
    demo_tick: u64,
) -> PollerUpdate {
    let now_str = Local::now().format("%H:%M:%S").to_string();

    if mode == DataSourceMode::Demo {
        let mut matches = build_demo_matches(demo_tick);
        matches.retain(|m| m.status.is_active() && enabled_sports.contains(&m.sport));
        return PollerUpdate {
            matches,
            updated_at: now_str,
            is_demo_fallback: true,
            status_note: Some("Demo Modu (Simülasyon)".to_string()),
        };
    }

    let mut all_matches = Vec::new();
    let mut errors = 0usize;

    for league in DEFAULT_LEAGUES {
        if !enabled_sports.contains(&league.sport) {
            continue;
        }
        match client.fetch_league(league) {
            Ok(mut list) => all_matches.append(&mut list),
            Err(_) => errors += 1,
        }
    }

    // Keep only actively ongoing events (exclude Upcoming / TBD and Finished)
    all_matches.retain(|m| {
        m.status.is_active()
            && !m.home.name.eq_ignore_ascii_case("TBD")
            && !m.away.name.eq_ignore_ascii_case("TBD")
    });

    // Sort: Live first, then Halftime
    all_matches.sort_by_key(|m| m.status.sort_rank());

    if all_matches.is_empty() && errors > 0 {
        // Graceful fallback to Demo data so the UI stays useful offline
        let mut fallback = build_demo_matches(demo_tick);
        fallback.retain(|m| m.status.is_active() && enabled_sports.contains(&m.sport));
        return PollerUpdate {
            matches: fallback,
            updated_at: now_str,
            is_demo_fallback: true,
            status_note: Some("Çevrimdışı · Demo verisi gösteriliyor".to_string()),
        };
    }

    PollerUpdate {
        matches: all_matches,
        updated_at: now_str,
        is_demo_fallback: false,
        status_note: if errors > 0 {
            Some(format!("Canlı · {} lig yanıt vermedi", errors))
        } else {
            None
        },
    }
}

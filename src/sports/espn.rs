use std::time::Duration;

use chrono::{DateTime, Local};
use serde_json::Value;

use super::model::{
    parse_hex_color, LeagueDef, MatchEvent, MatchStatus, Sport, SportMatch, TeamInfo,
};

const ESPN_BASE: &str = "https://site.api.espn.com/apis/site/v2/sports";

pub struct EspnClient {
    agent: ureq::Agent,
}

impl EspnClient {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(8))
            .user_agent("NotchScore/0.1 (OpenSource Rust Sports Notch)")
            .build();
        Self { agent }
    }

    pub fn fetch_league(&self, league: &LeagueDef) -> Result<Vec<SportMatch>, String> {
        let url = format!("{}/{}/scoreboard", ESPN_BASE, league.espn_path);
        let resp = self
            .agent
            .get(&url)
            .call()
            .map_err(|e| format!("{} ağ hatası: {}", league.short_name, e))?;

        let json: Value = resp
            .into_json()
            .map_err(|e| format!("{} JSON hatası: {}", league.short_name, e))?;

        let events = json
            .get("events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut matches = Vec::new();
        for event in events {
            match league.sport {
                Sport::Formula1 => {
                    if let Some(m) = parse_f1_event(&event, league) {
                        matches.push(m);
                    }
                }
                Sport::Tennis => {
                    matches.extend(parse_tennis_event(&event, league));
                }
                Sport::Football | Sport::Basketball => {
                    if let Some(m) = parse_team_event(&event, league) {
                        matches.push(m);
                    }
                }
            }
        }
        Ok(matches)
    }
}

fn parse_status(status_obj: Option<&Value>, event_date: Option<&str>) -> (MatchStatus, String) {
    let state = status_obj
        .and_then(|s| s.pointer("/type/state"))
        .and_then(|v| v.as_str())
        .unwrap_or("pre");

    let short_detail = status_obj
        .and_then(|s| s.pointer("/type/shortDetail"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let display_clock = status_obj
        .and_then(|s| s.get("displayClock"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let status_name = status_obj
        .and_then(|s| s.pointer("/type/name"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    match state {
        "in" => {
            if status_name.contains("HALFTIME") || short_detail.eq_ignore_ascii_case("HT") {
                (MatchStatus::Halftime, "İY".to_string())
            } else {
                let clock = if !short_detail.is_empty() {
                    short_detail.to_string()
                } else if !display_clock.is_empty() {
                    display_clock.to_string()
                } else {
                    "CANLI".to_string()
                };
                (MatchStatus::Live, clock)
            }
        }
        "post" => {
            let label = if short_detail.contains("FT") || short_detail.contains("Final") {
                "MS".to_string()
            } else if !short_detail.is_empty() {
                short_detail.to_string()
            } else {
                "MS".to_string()
            };
            (MatchStatus::Finished, label)
        }
        _ => {
            let time_str = event_date
                .and_then(|d| DateTime::parse_from_rfc3339(d).ok())
                .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
                .unwrap_or_else(|| {
                    if !short_detail.is_empty() {
                        short_detail.to_string()
                    } else {
                        "Yakında".to_string()
                    }
                });
            (MatchStatus::Upcoming, time_str)
        }
    }
}

fn parse_team_event(event: &Value, league: &LeagueDef) -> Option<SportMatch> {
    let id = event.get("id")?.as_str()?.to_string();
    let comp = event.get("competitions")?.as_array()?.first()?;
    let competitors = comp.get("competitors")?.as_array()?;
    if competitors.len() < 2 {
        return None;
    }

    let mut home_val = &competitors[0];
    let mut away_val = &competitors[1];
    for c in competitors {
        if c.get("homeAway").and_then(|v| v.as_str()) == Some("home") {
            home_val = c;
        } else if c.get("homeAway").and_then(|v| v.as_str()) == Some("away") {
            away_val = c;
        }
    }

    let (status, clock_display) = parse_status(
        comp.get("status").or_else(|| event.get("status")),
        event.get("date").and_then(|v| v.as_str()),
    );
    if !status.is_active() {
        return None;
    }

    let default_accent = league.sport.accent_rgb();
    let home = extract_team(home_val, default_accent, status);
    let away = extract_team(away_val, [148, 163, 184], status);

    let venue = comp
        .pointer("/venue/fullName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut events = Vec::new();
    if let Some(details) = comp.get("details").and_then(|v| v.as_array()) {
        for d in details.iter().rev().take(4) {
            let minute = d
                .pointer("/clock/displayValue")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let typ = d
                .pointer("/type/text")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let player = d
                .pointer("/athletesInvolved/0/shortName")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !player.is_empty() {
                events.push(MatchEvent {
                    minute,
                    description: format!("{} · {}", player, typ),
                });
            }
        }
    }

    Some(SportMatch {
        id: format!("{}:{}", league.id, id),
        sport: league.sport,
        league_id: league.id.to_string(),
        league_name: league.short_name.to_string(),
        status,
        clock_display,
        home,
        away,
        f1_standings: Vec::new(),
        detail_line: venue,
        events,
    })
}

fn extract_team(val: &Value, fallback_color: [u8; 3], status: MatchStatus) -> TeamInfo {
    let team = val.get("team");
    let name = team
        .and_then(|t| t.get("shortDisplayName").or_else(|| t.get("displayName")))
        .and_then(|v| v.as_str())
        .unwrap_or("TBD")
        .to_string();

    let short_code = team
        .and_then(|t| t.get("abbreviation"))
        .and_then(|v| v.as_str())
        .map(|s| s.chars().take(3).collect::<String>().to_uppercase())
        .unwrap_or_else(|| {
            name.chars()
                .filter(|c| c.is_alphanumeric())
                .take(3)
                .collect::<String>()
                .to_uppercase()
        });

    let score = if status == MatchStatus::Upcoming {
        "-".to_string()
    } else {
        val.get("score")
            .and_then(|v| v.as_str())
            .unwrap_or("0")
            .to_string()
    };

    let color_rgb = team
        .and_then(|t| t.get("color"))
        .and_then(|v| v.as_str())
        .map(|h| parse_hex_color(h, fallback_color))
        .unwrap_or(fallback_color);

    TeamInfo {
        name,
        short_code,
        score,
        color_rgb,
    }
}

fn parse_f1_event(event: &Value, league: &LeagueDef) -> Option<SportMatch> {
    let id = event.get("id")?.as_str()?.to_string();
    let name = event
        .get("shortName")
        .or_else(|| event.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("Formula 1 GP")
        .to_string();

    let competitions = event.get("competitions")?.as_array()?;
    // Prefer an active competition, otherwise the last (Race) competition
    let comp = competitions
        .iter()
        .find(|c| c.pointer("/status/type/state").and_then(|v| v.as_str()) == Some("in"))
        .or_else(|| competitions.last())?;

    let (status, clock_display) = parse_status(
        comp.get("status").or_else(|| event.get("status")),
        comp.get("date")
            .or_else(|| event.get("date"))
            .and_then(|v| v.as_str()),
    );
    if !status.is_active() {
        return None;
    }

    let mut standings = Vec::new();
    if let Some(competitors) = comp.get("competitors").and_then(|v| v.as_array()) {
        for (idx, c) in competitors.iter().take(5).enumerate() {
            let driver = c
                .pointer("/athlete/shortName")
                .or_else(|| c.pointer("/athlete/displayName"))
                .and_then(|v| v.as_str())
                .unwrap_or("DRV");
            let code = driver
                .split_whitespace()
                .last()
                .unwrap_or(driver)
                .chars()
                .take(3)
                .collect::<String>()
                .to_uppercase();
            let pos = format!("P{}", idx + 1);
            let color = match idx {
                0 => [244, 63, 94],
                1 => [251, 146, 60],
                2 => [56, 189, 248],
                _ => [148, 163, 184],
            };
            standings.push((pos, code, color));
        }
    }

    let p1 = standings
        .first()
        .map(|(_, c, _)| c.clone())
        .unwrap_or_else(|| "F1".to_string());
    let p2 = standings
        .get(1)
        .map(|(_, c, _)| c.clone())
        .unwrap_or_else(|| "GP".to_string());

    let circuit = comp
        .pointer("/venue/fullName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Some(SportMatch {
        id: format!("f1:{}", id),
        sport: Sport::Formula1,
        league_id: league.id.to_string(),
        league_name: name,
        status,
        clock_display,
        home: TeamInfo {
            name: p1.clone(),
            short_code: p1,
            score: "P1".to_string(),
            color_rgb: [244, 63, 94],
        },
        away: TeamInfo {
            name: p2.clone(),
            short_code: p2,
            score: "P2".to_string(),
            color_rgb: [56, 189, 248],
        },
        f1_standings: standings,
        detail_line: circuit,
        events: Vec::new(),
    })
}

fn parse_tennis_event(event: &Value, league: &LeagueDef) -> Vec<SportMatch> {
    let mut results = Vec::new();
    let tournament = event
        .get("shortName")
        .or_else(|| event.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(league.short_name);

    // ESPN tennis nests matches inside groupings -> competitions
    let groupings = event
        .get("groupings")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    for group in groupings {
        let Some(comps) = group.get("competitions").and_then(|v| v.as_array()) else {
            continue;
        };
        for comp in comps.iter().take(6) {
            let Some(competitors) = comp.get("competitors").and_then(|v| v.as_array()) else {
                continue;
            };
            if competitors.len() < 2 {
                continue;
            }
            let (status, clock_display) = parse_status(
                comp.get("status"),
                comp.get("date").and_then(|v| v.as_str()),
            );
            if !status.is_active() {
                continue;
            }

            let p1 = extract_tennis_player(&competitors[0], [163, 230, 53]);
            let p2 = extract_tennis_player(&competitors[1], [56, 189, 248]);
            let comp_id = comp
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("0");

            results.push(SportMatch {
                id: format!("{}:{}", league.id, comp_id),
                sport: Sport::Tennis,
                league_id: league.id.to_string(),
                league_name: tournament.to_string(),
                status,
                clock_display,
                home: p1,
                away: p2,
                f1_standings: Vec::new(),
                detail_line: tournament.to_string(),
                events: Vec::new(),
            });
        }
    }
    results
}

fn extract_tennis_player(val: &Value, color: [u8; 3]) -> TeamInfo {
    let name = val
        .pointer("/athlete/shortName")
        .or_else(|| val.pointer("/athlete/displayName"))
        .and_then(|v| v.as_str())
        .unwrap_or("Player")
        .to_string();

    let short_code = name
        .split_whitespace()
        .last()
        .unwrap_or(&name)
        .chars()
        .filter(|c| c.is_alphabetic())
        .take(3)
        .collect::<String>()
        .to_uppercase();

    // Build sets string like "6 4" from linescores if present
    let score = val
        .get("linescores")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s.get("value").and_then(|v| v.as_f64()).map(|n| format!("{}", n as i32)))
                .collect::<Vec<_>>()
                .join("-")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "-".to_string());

    TeamInfo {
        name,
        short_code,
        score,
        color_rgb: color,
    }
}

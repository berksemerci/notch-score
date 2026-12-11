use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sport {
    Football,
    Basketball,
    Formula1,
    Tennis,
}

impl Sport {
    pub const ALL: [Sport; 4] = [
        Sport::Football,
        Sport::Basketball,
        Sport::Formula1,
        Sport::Tennis,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Sport::Football => "Football",
            Sport::Basketball => "Basketball",
            Sport::Formula1 => "Formula 1",
            Sport::Tennis => "Tennis",
        }
    }

    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            Sport::Football => [52, 211, 153],   // Emerald
            Sport::Basketball => [251, 146, 60], // Amber Orange
            Sport::Formula1 => [244, 63, 94],    // Racing Rose/Red
            Sport::Tennis => [163, 230, 53],     // Court Lime
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeagueDef {
    pub id: &'static str,
    pub name: &'static str,
    pub short_name: &'static str,
    pub sport: Sport,
    pub espn_path: &'static str,
}

pub const DEFAULT_LEAGUES: &[LeagueDef] = &[
    // Football
    LeagueDef {
        id: "tur.1",
        name: "Trendyol Süper Lig",
        short_name: "Süper Lig",
        sport: Sport::Football,
        espn_path: "soccer/tur.1",
    },
    LeagueDef {
        id: "uefa.champions",
        name: "UEFA Champions League",
        short_name: "UCL",
        sport: Sport::Football,
        espn_path: "soccer/uefa.champions",
    },
    LeagueDef {
        id: "eng.1",
        name: "Premier League",
        short_name: "PL",
        sport: Sport::Football,
        espn_path: "soccer/eng.1",
    },
    LeagueDef {
        id: "esp.1",
        name: "LaLiga",
        short_name: "LaLiga",
        sport: Sport::Football,
        espn_path: "soccer/esp.1",
    },
    LeagueDef {
        id: "ger.1",
        name: "Bundesliga",
        short_name: "Bundesliga",
        sport: Sport::Football,
        espn_path: "soccer/ger.1",
    },
    LeagueDef {
        id: "ita.1",
        name: "Serie A",
        short_name: "Serie A",
        sport: Sport::Football,
        espn_path: "soccer/ita.1",
    },
    // Basketball
    LeagueDef {
        id: "nba",
        name: "NBA",
        short_name: "NBA",
        sport: Sport::Basketball,
        espn_path: "basketball/nba",
    },
    LeagueDef {
        id: "euroleague",
        name: "EuroLeague",
        short_name: "EuroLeague",
        sport: Sport::Basketball,
        espn_path: "basketball/eur.euroliga",
    },
    // Formula 1
    LeagueDef {
        id: "f1",
        name: "Formula 1",
        short_name: "F1",
        sport: Sport::Formula1,
        espn_path: "racing/f1",
    },
    // Tennis
    LeagueDef {
        id: "atp",
        name: "ATP Tour",
        short_name: "ATP",
        sport: Sport::Tennis,
        espn_path: "tennis/atp",
    },
    LeagueDef {
        id: "wta",
        name: "WTA Tour",
        short_name: "WTA",
        sport: Sport::Tennis,
        espn_path: "tennis/wta",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchStatus {
    Live,
    Halftime,
    Upcoming,
    Finished,
}

impl MatchStatus {
    pub fn is_active(self) -> bool {
        matches!(self, MatchStatus::Live | MatchStatus::Halftime)
    }

    pub fn sort_rank(self) -> u8 {
        match self {
            MatchStatus::Live => 0,
            MatchStatus::Halftime => 1,
            MatchStatus::Upcoming => 2,
            MatchStatus::Finished => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamInfo {
    pub name: String,
    pub short_code: String,
    pub score: String,
    pub color_rgb: [u8; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEvent {
    pub minute: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SportMatch {
    pub id: String,
    pub sport: Sport,
    pub league_id: String,
    pub league_name: String,
    pub status: MatchStatus,
    /// e.g. "67'", "Q3 04:12", "LAP 42/78", "SET 2", "20:00", "MS"
    pub clock_display: String,
    pub home: TeamInfo,
    pub away: TeamInfo,
    /// Optional compact summary for non-head-to-head sports like F1 (e.g. "P1 VER · P2 NOR · P3 LEC")
    pub f1_standings: Vec<(String, String, [u8; 3])>,
    /// Optional extra detail line (venue, sets breakdown, circuit name)
    pub detail_line: String,
    /// Recent key events (goals, cards, fastest laps)
    pub events: Vec<MatchEvent>,
}

impl SportMatch {
    pub fn score_signature(&self) -> String {
        format!("{}:{}", self.home.score, self.away.score)
    }
}

/// Parse a 6-character hex string like "A32638" or "#A32638" into RGB.
pub fn parse_hex_color(hex: &str, fallback: [u8; 3]) -> [u8; 3] {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() != 6 {
        return fallback;
    }
    let r = u8::from_str_radix(&cleaned[0..2], 16);
    let g = u8::from_str_radix(&cleaned[2..4], 16);
    let b = u8::from_str_radix(&cleaned[4..6], 16);
    match (r, g, b) {
        (Ok(r), Ok(g), Ok(b)) => {
            // Avoid overly dark colors that disappear on dark glass
            if r < 40 && g < 40 && b < 40 {
                [r.saturating_add(75), g.saturating_add(75), b.saturating_add(85)]
            } else {
                [r, g, b]
            }
        }
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sports::demo::build_demo_matches;

    #[test]
    fn parses_hex_colors_and_lifts_near_black() {
        assert_eq!(parse_hex_color("#34D399", [0, 0, 0]), [52, 211, 153]);
        assert_eq!(parse_hex_color("invalid", [10, 20, 30]), [10, 20, 30]);
        let lifted = parse_hex_color("050505", [0, 0, 0]);
        assert!(lifted[0] > 40 && lifted[1] > 40 && lifted[2] > 40);
    }

    #[test]
    fn demo_matches_cover_all_sports_and_are_active_only() {
        let matches = build_demo_matches(0);
        assert!(matches.iter().all(|m| m.status.is_active()));
        for sport in Sport::ALL {
            assert!(
                matches.iter().any(|m| m.sport == sport),
                "missing demo match for {:?}",
                sport
            );
        }
        let later = build_demo_matches(10);
        assert_ne!(matches[0].score_signature(), later[0].score_signature());
    }
}

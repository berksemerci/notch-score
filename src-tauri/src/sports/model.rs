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

    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            Sport::Football => [52, 211, 153],
            Sport::Basketball => [251, 146, 60],
            Sport::Formula1 => [244, 63, 94],
            Sport::Tennis => [163, 230, 53],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeagueDef {
    pub id: &'static str,
    pub short_name: &'static str,
    pub sport: Sport,
    pub espn_path: &'static str,
}

pub const DEFAULT_LEAGUES: &[LeagueDef] = &[
    LeagueDef { id: "tur.1", short_name: "Süper Lig", sport: Sport::Football, espn_path: "soccer/tur.1" },
    LeagueDef { id: "uefa.champions", short_name: "UCL", sport: Sport::Football, espn_path: "soccer/uefa.champions" },
    LeagueDef { id: "eng.1", short_name: "Premier League", sport: Sport::Football, espn_path: "soccer/eng.1" },
    LeagueDef { id: "esp.1", short_name: "LaLiga", sport: Sport::Football, espn_path: "soccer/esp.1" },
    LeagueDef { id: "ger.1", short_name: "Bundesliga", sport: Sport::Football, espn_path: "soccer/ger.1" },
    LeagueDef { id: "ita.1", short_name: "Serie A", sport: Sport::Football, espn_path: "soccer/ita.1" },
    LeagueDef { id: "nba", short_name: "NBA", sport: Sport::Basketball, espn_path: "basketball/nba" },
    LeagueDef { id: "euroleague", short_name: "EuroLeague", sport: Sport::Basketball, espn_path: "basketball/eur.euroliga" },
    LeagueDef { id: "f1", short_name: "Formula 1", sport: Sport::Formula1, espn_path: "racing/f1" },
    LeagueDef { id: "atp", short_name: "ATP Tour", sport: Sport::Tennis, espn_path: "tennis/atp" },
    LeagueDef { id: "wta", short_name: "WTA Tour", sport: Sport::Tennis, espn_path: "tennis/wta" },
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
    pub clock_display: String,
    pub progress_pct: u8,
    pub home: TeamInfo,
    pub away: TeamInfo,
    pub f1_standings: Vec<(String, String, [u8; 3])>,
    pub detail_line: String,
    pub events: Vec<MatchEvent>,
}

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
            if r < 40 && g < 40 && b < 40 {
                [r.saturating_add(75), g.saturating_add(75), b.saturating_add(85)]
            } else {
                [r, g, b]
            }
        }
        _ => fallback,
    }
}

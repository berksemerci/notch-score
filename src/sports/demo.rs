use super::model::{MatchEvent, MatchStatus, Sport, SportMatch, TeamInfo};

/// Generates rich, realistic live sports scores for Demo Mode (and offline preview)
/// with a ticking simulation counter so the user can watch live clocks & score flashes.
pub fn build_demo_matches(tick: u64) -> Vec<SportMatch> {
    let football_min = 64 + ((tick / 3) % 26);
    let gs_goals = if tick >= 6 { 2 } else { 1 };
    let nba_sec = 59u64.saturating_sub((tick * 7) % 60);
    let nba_min = 4u64.saturating_sub(((tick * 7) / 60) % 5);
    let lal_pts = 98 + ((tick / 4) % 8) * 2;
    let bos_pts = 96 + ((tick / 5) % 7) * 3;
    let f1_lap = 42 + ((tick / 4) % 36);

    vec![
        SportMatch {
            id: "demo:gs-fb".to_string(),
            sport: Sport::Football,
            league_id: "tur.1".to_string(),
            league_name: "Süper Lig".to_string(),
            status: MatchStatus::Live,
            clock_display: format!("{}'", football_min),
            home: TeamInfo {
                name: "Galatasaray".to_string(),
                short_code: "GS".to_string(),
                score: gs_goals.to_string(),
                color_rgb: [234, 179, 8],
            },
            away: TeamInfo {
                name: "Fenerbahçe".to_string(),
                short_code: "FB".to_string(),
                score: "1".to_string(),
                color_rgb: [59, 130, 246],
            },
            f1_standings: Vec::new(),
            detail_line: "RAMS Park · İstanbul".to_string(),
            events: vec![
                MatchEvent {
                    minute: "62'".to_string(),
                    description: "Osimhen · Gol".to_string(),
                },
                MatchEvent {
                    minute: "41'".to_string(),
                    description: "Tadić · Gol (P)".to_string(),
                },
                MatchEvent {
                    minute: "19'".to_string(),
                    description: "Barış Alper · Gol".to_string(),
                },
            ],
        },
        SportMatch {
            id: "demo:rma-mci".to_string(),
            sport: Sport::Football,
            league_id: "uefa.champions".to_string(),
            league_name: "UCL".to_string(),
            status: MatchStatus::Live,
            clock_display: format!("{}'", 78 + ((tick / 3) % 12)),
            home: TeamInfo {
                name: "Real Madrid".to_string(),
                short_code: "RMA".to_string(),
                score: "3".to_string(),
                color_rgb: [226, 232, 240],
            },
            away: TeamInfo {
                name: "Man City".to_string(),
                short_code: "MCI".to_string(),
                score: "2".to_string(),
                color_rgb: [56, 189, 248],
            },
            f1_standings: Vec::new(),
            detail_line: "Santiago Bernabéu · Madrid".to_string(),
            events: vec![
                MatchEvent {
                    minute: "74'".to_string(),
                    description: "Mbappé · Gol".to_string(),
                },
                MatchEvent {
                    minute: "58'".to_string(),
                    description: "Haaland · Gol".to_string(),
                },
            ],
        },
        SportMatch {
            id: "demo:lal-bos".to_string(),
            sport: Sport::Basketball,
            league_id: "nba".to_string(),
            league_name: "NBA".to_string(),
            status: MatchStatus::Live,
            clock_display: format!("Q4 {:02}:{:02}", nba_min, nba_sec),
            home: TeamInfo {
                name: "LA Lakers".to_string(),
                short_code: "LAL".to_string(),
                score: lal_pts.to_string(),
                color_rgb: [192, 132, 252],
            },
            away: TeamInfo {
                name: "Boston Celtics".to_string(),
                short_code: "BOS".to_string(),
                score: bos_pts.to_string(),
                color_rgb: [52, 211, 153],
            },
            f1_standings: Vec::new(),
            detail_line: "Crypto.com Arena · Los Angeles".to_string(),
            events: vec![
                MatchEvent {
                    minute: "Q4".to_string(),
                    description: "L. James · 31 PTS · 8 AST".to_string(),
                },
                MatchEvent {
                    minute: "Q4".to_string(),
                    description: "J. Tatum · 29 PTS · 9 REB".to_string(),
                },
            ],
        },
        SportMatch {
            id: "demo:f1-monaco".to_string(),
            sport: Sport::Formula1,
            league_id: "f1".to_string(),
            league_name: "Monaco Grand Prix".to_string(),
            status: MatchStatus::Live,
            clock_display: format!("TUR {}/78", f1_lap),
            home: TeamInfo {
                name: "Verstappen".to_string(),
                short_code: "VER".to_string(),
                score: "P1".to_string(),
                color_rgb: [59, 130, 246],
            },
            away: TeamInfo {
                name: "Norris".to_string(),
                short_code: "NOR".to_string(),
                score: "P2".to_string(),
                color_rgb: [251, 146, 60],
            },
            f1_standings: vec![
                ("P1".to_string(), "VER".to_string(), [59, 130, 246]),
                ("P2".to_string(), "NOR".to_string(), [251, 146, 60]),
                ("P3".to_string(), "LEC".to_string(), [244, 63, 94]),
                ("P4".to_string(), "HAM".to_string(), [244, 63, 94]),
                ("P5".to_string(), "PIA".to_string(), [251, 146, 60]),
            ],
            detail_line: "Circuit de Monaco · Monte Carlo".to_string(),
            events: vec![MatchEvent {
                minute: format!("L{}", f1_lap.saturating_sub(1)),
                description: "En Hızlı Tur · VER 1:12.408".to_string(),
            }],
        },
        SportMatch {
            id: "demo:alc-sin".to_string(),
            sport: Sport::Tennis,
            league_id: "atp".to_string(),
            league_name: "ATP Finals".to_string(),
            status: MatchStatus::Live,
            clock_display: "SET 3".to_string(),
            home: TeamInfo {
                name: "C. Alcaraz".to_string(),
                short_code: "ALC".to_string(),
                score: "6-4 5-7 4".to_string(),
                color_rgb: [163, 230, 53],
            },
            away: TeamInfo {
                name: "J. Sinner".to_string(),
                short_code: "SIN".to_string(),
                score: "4-6 7-5 3".to_string(),
                color_rgb: [56, 189, 248],
            },
            f1_standings: Vec::new(),
            detail_line: "Inalpi Arena · Torino".to_string(),
            events: vec![MatchEvent {
                minute: "SET 3".to_string(),
                description: "Servis: C. Alcaraz (30-15)".to_string(),
            }],
        },
        SportMatch {
            id: "demo:ars-liv".to_string(),
            sport: Sport::Football,
            league_id: "eng.1".to_string(),
            league_name: "PL".to_string(),
            status: MatchStatus::Upcoming,
            clock_display: "22:00".to_string(),
            home: TeamInfo {
                name: "Arsenal".to_string(),
                short_code: "ARS".to_string(),
                score: "-".to_string(),
                color_rgb: [239, 68, 68],
            },
            away: TeamInfo {
                name: "Liverpool".to_string(),
                short_code: "LIV".to_string(),
                score: "-".to_string(),
                color_rgb: [220, 38, 38],
            },
            f1_standings: Vec::new(),
            detail_line: "Emirates Stadium · London".to_string(),
            events: Vec::new(),
        },
        SportMatch {
            id: "demo:efes-oly".to_string(),
            sport: Sport::Basketball,
            league_id: "euroleague".to_string(),
            league_name: "EuroLeague".to_string(),
            status: MatchStatus::Finished,
            clock_display: "MS".to_string(),
            home: TeamInfo {
                name: "Anadolu Efes".to_string(),
                short_code: "EFS".to_string(),
                score: "88".to_string(),
                color_rgb: [56, 189, 248],
            },
            away: TeamInfo {
                name: "Olympiacos".to_string(),
                short_code: "OLY".to_string(),
                score: "82".to_string(),
                color_rgb: [239, 68, 68],
            },
            f1_standings: Vec::new(),
            detail_line: "Basketbol Gelişim Merkezi · İstanbul".to_string(),
            events: Vec::new(),
        },
    ]
}

export type Sport = "Football" | "Basketball" | "Formula1" | "Tennis";

export type MatchStatus = "Live" | "Halftime" | "Upcoming" | "Finished";

export type GlassThemeMode = "Dark" | "Light";

export interface TeamInfo {
  name: string;
  short_code: string;
  score: string;
  color_rgb: [number, number, number];
}

export interface MatchEvent {
  minute: string;
  description: string;
}

export interface SportMatch {
  id: string;
  sport: Sport;
  league_id: string;
  league_name: string;
  status: MatchStatus;
  clock_display: string;
  progress_pct: number;
  home: TeamInfo;
  away: TeamInfo;
  f1_standings: [string, string, [number, number, number]][];
  detail_line: string;
  events: MatchEvent[];
}

export interface SportsSnapshot {
  matches: SportMatch[];
  updated_at: string;
  status_note: string | null;
}

export interface AppConfig {
  theme: GlassThemeMode;
  glass_opacity: number;
  glass_blur: number;
  hover_to_expand: boolean;
  refresh_interval_secs: number;
  auto_cycle_secs: number;
  enabled_sports: Sport[];
  enabled_leagues: string[];
  favorite_leagues: string[];
  hidden_favorite_leagues: string[];
  favorite_entities: string[];
  hidden_favorite_entities: string[];
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  release_url: string;
  error: string | null;
}

export const ALL_SPORTS: Sport[] = ["Football", "Basketball", "Formula1", "Tennis"];

export function sportLabel(sport: Sport): string {
  switch (sport) {
    case "Football":
      return "Football";
    case "Basketball":
      return "Basketball";
    case "Formula1":
      return "Formula 1";
    case "Tennis":
      return "Tennis";
  }
}

export function sportAccent(sport: Sport): string {
  switch (sport) {
    case "Football":
      return "#34d399";
    case "Basketball":
      return "#fb923c";
    case "Formula1":
      return "#f43f5e";
    case "Tennis":
      return "#a3e635";
  }
}

export function rgbCss(rgb: [number, number, number]): string {
  return `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;
}

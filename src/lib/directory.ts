import type { Sport } from "../types";

export interface LeagueCatalogItem {
  id: string;
  label: string;
  sport: Sport;
}

export interface EntityCatalogItem {
  code: string;
  name: string;
  sport: Sport;
  color: string;
}

export const LEAGUE_CATALOG: LeagueCatalogItem[] = [
  { id: "tur.1", label: "Süper Lig", sport: "Football" },
  { id: "uefa.champions", label: "UCL", sport: "Football" },
  { id: "eng.1", label: "Premier League", sport: "Football" },
  { id: "esp.1", label: "LaLiga", sport: "Football" },
  { id: "ger.1", label: "Bundesliga", sport: "Football" },
  { id: "ita.1", label: "Serie A", sport: "Football" },
  { id: "nba", label: "NBA", sport: "Basketball" },
  { id: "euroleague", label: "EuroLeague", sport: "Basketball" },
  { id: "f1", label: "Formula 1", sport: "Formula1" },
  { id: "atp", label: "ATP Tour", sport: "Tennis" },
  { id: "wta", label: "WTA Tour", sport: "Tennis" },
];

export const ENTITY_DIRECTORY: EntityCatalogItem[] = [
  // Football
  { code: "GS", name: "Galatasaray", sport: "Football", color: "#eab308" },
  { code: "FB", name: "Fenerbahçe", sport: "Football", color: "#3b82f6" },
  { code: "BJK", name: "Beşiktaş", sport: "Football", color: "#e2e8f0" },
  { code: "TS", name: "Trabzonspor", sport: "Football", color: "#991b1b" },
  { code: "RMA", name: "Real Madrid", sport: "Football", color: "#e2e8f0" },
  { code: "BAR", name: "FC Barcelona", sport: "Football", color: "#ef4444" },
  { code: "MCI", name: "Manchester City", sport: "Football", color: "#38bdf8" },
  { code: "ARS", name: "Arsenal", sport: "Football", color: "#ef4444" },
  { code: "LIV", name: "Liverpool", sport: "Football", color: "#dc2626" },
  { code: "CHE", name: "Chelsea", sport: "Football", color: "#2563eb" },
  { code: "BAY", name: "Bayern Munich", sport: "Football", color: "#dc2626" },
  { code: "INT", name: "Inter Milan", sport: "Football", color: "#2563eb" },
  { code: "PSG", name: "Paris SG", sport: "Football", color: "#1d4ed8" },
  // Basketball
  { code: "LAL", name: "LA Lakers", sport: "Basketball", color: "#a855f7" },
  { code: "BOS", name: "Boston Celtics", sport: "Basketball", color: "#10b981" },
  { code: "GSW", name: "Golden State Warriors", sport: "Basketball", color: "#facc15" },
  { code: "DEN", name: "Denver Nuggets", sport: "Basketball", color: "#38bdf8" },
  { code: "EFS", name: "Anadolu Efes", sport: "Basketball", color: "#38bdf8" },
  { code: "FBB", name: "Fenerbahçe Beko", sport: "Basketball", color: "#facc15" },
  // Formula 1
  { code: "VER", name: "Max Verstappen", sport: "Formula1", color: "#3b82f6" },
  { code: "NOR", name: "Lando Norris", sport: "Formula1", color: "#fb923c" },
  { code: "LEC", name: "Charles Leclerc", sport: "Formula1", color: "#f43f5e" },
  { code: "HAM", name: "Lewis Hamilton", sport: "Formula1", color: "#f43f5e" },
  { code: "PIA", name: "Oscar Piastri", sport: "Formula1", color: "#fb923c" },
  { code: "RUS", name: "George Russell", sport: "Formula1", color: "#2dd4bf" },
  // Tennis
  { code: "ALC", name: "Carlos Alcaraz", sport: "Tennis", color: "#a3e635" },
  { code: "SIN", name: "Jannik Sinner", sport: "Tennis", color: "#38bdf8" },
  { code: "DJO", name: "Novak Djokovic", sport: "Tennis", color: "#e2e8f0" },
  { code: "SWI", name: "Iga Świątek", sport: "Tennis", color: "#f472b6" },
  { code: "SAB", name: "Aryna Sabalenka", sport: "Tennis", color: "#fb923c" },
];

export function leagueLabelById(id: string): string {
  return LEAGUE_CATALOG.find((l) => l.id === id)?.label ?? id;
}

export function entityByCode(code: string): EntityCatalogItem | undefined {
  return ENTITY_DIRECTORY.find((e) => e.code === code);
}

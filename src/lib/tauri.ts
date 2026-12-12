import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppConfig, SportsSnapshot, UpdateCheckResult } from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const DEFAULT_CONFIG: AppConfig = {
  theme: "Dark",
  glass_opacity: 0.68,
  glass_blur: 28,
  hover_to_expand: true,
  refresh_interval_secs: 25,
  auto_cycle_secs: 12,
  enabled_sports: ["Football", "Basketball", "Formula1", "Tennis"],
  enabled_leagues: [
    "tur.1",
    "uefa.champions",
    "eng.1",
    "esp.1",
    "ger.1",
    "ita.1",
    "nba",
    "euroleague",
    "f1",
    "atp",
    "wta",
  ],
  favorite_leagues: ["tur.1", "uefa.champions", "eng.1", "nba", "f1", "atp"],
  hidden_favorite_leagues: [],
  favorite_entities: ["GS", "RMA", "LAL", "VER", "ALC"],
  hidden_favorite_entities: [],
};

export async function fetchInitialConfig(): Promise<AppConfig> {
  if (!isTauriRuntime()) return DEFAULT_CONFIG;
  return invoke<AppConfig>("get_config");
}

export async function persistConfig(config: AppConfig): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("save_config", { config });
}

export async function fetchInitialSnapshot(): Promise<SportsSnapshot> {
  if (!isTauriRuntime()) {
    return {
      matches: [],
      updated_at: "--:--:--",
      status_note: "Run via `npm run tauri dev` for live ESPN data",
    };
  }
  return invoke<SportsSnapshot>("get_snapshot");
}

export async function triggerRefresh(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("refresh_scores");
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  if (!isTauriRuntime()) {
    return {
      current_version: "0.2.0",
      latest_version: "0.2.0",
      has_update: false,
      release_url: "https://github.com/berksemerci/notch-score/releases",
      error: null,
    };
  }
  return invoke<UpdateCheckResult>("check_for_updates");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("open_external_url", { url });
}

export async function setNotchWindowSize(width: number, height: number): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_notch_size", { width, height });
}

export async function quitApplication(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("quit_app");
}

export async function onSportsUpdate(
  cb: (snapshot: SportsSnapshot) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<SportsSnapshot>("sports-update", (event) => cb(event.payload));
}

export async function onTrayAction(cb: (action: string) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<string>("tray-action", (event) => cb(event.payload));
}

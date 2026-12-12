import { useMemo, useState, type CSSProperties } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  ChevronUp,
  Coffee,
  ExternalLink,
  Moon,
  Power,
  RefreshCw,
  Search,
  Sun,
  X,
} from "lucide-react";
import {
  ENTITY_DIRECTORY,
  LEAGUE_CATALOG,
  entityByCode,
  leagueLabelById,
} from "../lib/directory";
import { checkForUpdates, openExternalUrl } from "../lib/tauri";
import {
  ALL_SPORTS,
  rgbCss,
  sportAccent,
  sportLabel,
  type AppConfig,
  type Sport,
  type SportMatch,
  type UpdateCheckResult,
} from "../types";

export type DrawerTab = "live" | "favorites" | "settings" | "about";
type SettingsSub = "general" | "sports";

interface EditorialDrawerProps {
  glassClass: string;
  config: AppConfig;
  matches: SportMatch[];
  featured: SportMatch | null;
  updatedAt: string;
  statusNote: string | null;
  onUpdateConfig: (next: AppConfig) => void;
  onSelectMatch: (id: string) => void;
  onRefresh: () => void;
  onCollapse: () => void;
  onQuit: () => void;
}

export function EditorialDrawer({
  glassClass,
  config,
  matches,
  featured,
  updatedAt,
  statusNote,
  onUpdateConfig,
  onSelectMatch,
  onRefresh,
  onCollapse,
  onQuit,
}: EditorialDrawerProps) {
  const [tab, setTab] = useState<DrawerTab>("live");
  const [settingsSub, setSettingsSub] = useState<SettingsSub>("general");
  const [search, setSearch] = useState("");
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(
    null,
  );

  const visibleFavoriteLeagues = useMemo(
    () =>
      config.favorite_leagues
        .filter((id) => config.enabled_leagues.includes(id))
        .slice(0, 10),
    [config.favorite_leagues, config.enabled_leagues],
  );

  const visibleFavoriteEntities = useMemo(
    () =>
      config.favorite_entities
        .slice(0, 10)
        .map((code) => entityByCode(code))
        .filter((e): e is NonNullable<typeof e> => Boolean(e)),
    [config.favorite_entities],
  );

  const searchResults = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return [];
    return ENTITY_DIRECTORY.filter(
      (d) =>
        d.name.toLowerCase().includes(q) ||
        d.code.toLowerCase().includes(q) ||
        sportLabel(d.sport).toLowerCase().includes(q),
    ).slice(0, 6);
  }, [search]);

  const toggleHideFavLeague = (id: string) => {
    const hidden = config.hidden_favorite_leagues.includes(id)
      ? config.hidden_favorite_leagues.filter((x) => x !== id)
      : [...config.hidden_favorite_leagues, id];
    onUpdateConfig({ ...config, hidden_favorite_leagues: hidden });
  };

  const toggleHideFavEntity = (code: string) => {
    const hidden = config.hidden_favorite_entities.includes(code)
      ? config.hidden_favorite_entities.filter((x) => x !== code)
      : [...config.hidden_favorite_entities, code];
    onUpdateConfig({ ...config, hidden_favorite_entities: hidden });
  };

  const toggleSport = (sport: Sport) => {
    const exists = config.enabled_sports.includes(sport);
    if (exists && config.enabled_sports.length <= 1) return;
    const enabled_sports = exists
      ? config.enabled_sports.filter((s) => s !== sport)
      : [...config.enabled_sports, sport];
    onUpdateConfig({ ...config, enabled_sports });
  };

  const toggleEnabledLeague = (id: string) => {
    const exists = config.enabled_leagues.includes(id);
    if (exists && config.enabled_leagues.length <= 1) return;
    const enabled_leagues = exists
      ? config.enabled_leagues.filter((x) => x !== id)
      : [...config.enabled_leagues, id];
    let favorite_leagues = config.favorite_leagues;
    if (!exists && !favorite_leagues.includes(id) && favorite_leagues.length < 10) {
      favorite_leagues = [...favorite_leagues, id];
    }
    onUpdateConfig({ ...config, enabled_leagues, favorite_leagues });
  };

  const toggleFavEntity = (code: string) => {
    const exists = config.favorite_entities.includes(code);
    if (exists) {
      onUpdateConfig({
        ...config,
        favorite_entities: config.favorite_entities.filter((c) => c !== code),
        hidden_favorite_entities: config.hidden_favorite_entities.filter(
          (c) => c !== code,
        ),
      });
    } else if (config.favorite_entities.length < 10) {
      onUpdateConfig({
        ...config,
        favorite_entities: [...config.favorite_entities, code],
      });
    }
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    const res = await checkForUpdates();
    setUpdateResult(res);
    setCheckingUpdate(false);
  };

  const isFavCode = (code: string) =>
    config.favorite_entities.includes(code) &&
    !config.hidden_favorite_entities.includes(code);

  const blurPct = `${(config.glass_blur / 44) * 100}%`;
  const opPct = `${((Math.round(config.glass_opacity * 100) - 35) / 53) * 100}%`;

  return (
    <motion.div
      layoutId="notch-shell"
      initial={{ opacity: 0, scale: 0.94, y: -8 }}
      animate={{ opacity: 1, scale: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.94, y: -8 }}
      transition={{ type: "spring", stiffness: 380, damping: 39, mass: 1 }}
      className={`${glassClass} w-[412px] rounded-b-[26px] px-5 pt-3 pb-4 select-none`}
    >
      {/* Top Editorial Navigation */}
      <div className="flex items-center justify-between pb-2.5 mb-3 border-b hair">
        <div className="flex items-center gap-1 text-[11px]">
          {(
            [
              ["live", "Live"],
              ["favorites", "Favorites"],
              ["settings", "Settings"],
              ["about", "About"],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              onClick={() => setTab(key)}
              className={`px-2 py-1 rounded-full transition flex items-center gap-1.5 ${
                tab === key
                  ? "pill-on font-semibold"
                  : "dim hover:opacity-100"
              }`}
            >
              {key === "live" && (
                <span className="h-1.5 w-1.5 rounded-full bg-rose-500" />
              )}
              <span>{label}</span>
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1">
          <button
            onClick={onRefresh}
            className="pill h-6 w-6 rounded-full flex items-center justify-center transition"
            title="Refresh Live Scores"
          >
            <RefreshCw className="w-3 h-3" />
          </button>
          <button
            onClick={() =>
              onUpdateConfig({
                ...config,
                theme: config.theme === "Dark" ? "Light" : "Dark",
              })
            }
            className="pill h-6 w-6 rounded-full flex items-center justify-center transition"
            title="Toggle Dark / Light Glass"
          >
            {config.theme === "Dark" ? (
              <Sun className="w-3 h-3" />
            ) : (
              <Moon className="w-3 h-3" />
            )}
          </button>
          <button
            onClick={onCollapse}
            className="pill h-6 w-6 rounded-full flex items-center justify-center transition"
            title="Collapse to Compact Notch"
          >
            <ChevronUp className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Animated Tab Body */}
      <AnimatePresence mode="wait">
        {tab === "live" && (
          <motion.div
            key="tab-live"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16 }}
          >
            {!featured ? (
              <div className="py-10 text-center space-y-1">
                <div className="text-[13px] font-semibold">
                  No active live events right now
                </div>
                <div className="text-[11px] dim">
                  {statusNote ?? `Checked at ${updatedAt} · Live API`}
                </div>
              </div>
            ) : (
              <>
                {/* Editorial Hero Scoreboard */}
                <div className="space-y-2 pb-3 border-b hair">
                  {featured.sport === "Formula1" &&
                  featured.f1_standings.length > 0 ? (
                    <div className="space-y-1.5">
                      {featured.f1_standings.slice(0, 4).map(([pos, drv, rgb]) => (
                        <div
                          key={pos}
                          className="flex items-center justify-between text-[13px]"
                        >
                          <span className="flex items-center gap-2 font-semibold">
                            <span className="text-[11px] dim w-5 tabular">
                              {pos}
                            </span>
                            <span
                              className="h-3 w-1 rounded-full"
                              style={{ backgroundColor: rgbCss(rgb) }}
                            />
                            <span>{drv}</span>
                            {isFavCode(drv) && (
                              <span className="text-amber-400 text-[10px]">
                                ★
                              </span>
                            )}
                          </span>
                          <span className="text-[11px] font-mono dim">
                            {pos === "P1" ? "LEADER" : "LIVE"}
                          </span>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <>
                      <div className="flex items-center justify-between gap-2">
                        <span className="flex items-center gap-2.5 text-[15.5px] font-semibold tracking-tight truncate">
                          <span
                            className="h-2.5 w-2.5 rounded-full shrink-0"
                            style={{
                              backgroundColor: rgbCss(featured.home.color_rgb),
                            }}
                          />
                          <span className="truncate">{featured.home.name}</span>
                          {isFavCode(featured.home.short_code) && (
                            <span className="text-amber-400 text-[11px]">★</span>
                          )}
                        </span>
                        <span className="text-[22px] font-bold tabular leading-none shrink-0">
                          {featured.home.score}
                        </span>
                      </div>

                      <div className="flex items-center justify-between gap-2">
                        <span className="flex items-center gap-2.5 text-[15.5px] font-semibold tracking-tight truncate">
                          <span
                            className="h-2.5 w-2.5 rounded-full shrink-0"
                            style={{
                              backgroundColor: rgbCss(featured.away.color_rgb),
                            }}
                          />
                          <span className="truncate">{featured.away.name}</span>
                          {isFavCode(featured.away.short_code) && (
                            <span className="text-amber-400 text-[11px]">★</span>
                          )}
                        </span>
                        <span className="text-[22px] font-bold tabular leading-none shrink-0">
                          {featured.away.score}
                        </span>
                      </div>
                    </>
                  )}

                  <div className="flex items-center justify-between text-[11px] dim pt-0.5">
                    <span className="truncate pr-2">
                      {featured.league_name}
                      {featured.events[0]
                        ? ` · ${featured.events[0].minute} ${featured.events[0].description}`
                        : featured.detail_line
                          ? ` · ${featured.detail_line}`
                          : ""}
                    </span>
                    <span
                      className="font-semibold tabular shrink-0"
                      style={{ color: sportAccent(featured.sport) }}
                    >
                      {featured.clock_display}
                    </span>
                  </div>
                </div>

                {/* Whisper-Soft Hairline Active Live Events List */}
                <div className="divide-y hair-soft mt-1 max-h-[172px] overflow-y-auto">
                  {matches.map((item) => {
                    const active = item.id === featured.id;
                    const fav =
                      isFavCode(item.home.short_code) ||
                      isFavCode(item.away.short_code);
                    const scoreStr =
                      item.sport === "Formula1"
                        ? item.f1_standings[0]?.[1] ?? "F1"
                        : `${item.home.score} : ${item.away.score}`;
                    return (
                      <button
                        key={item.id}
                        onClick={() => onSelectMatch(item.id)}
                        className={`w-full py-2 flex items-center justify-between text-left text-[12px] transition ${
                          active ? "font-semibold" : "dim hover:opacity-100"
                        }`}
                      >
                        <span className="flex items-center gap-2 min-w-0">
                          <span
                            className={`h-1.5 w-1.5 rounded-full shrink-0 ${
                              active ? "bg-emerald-400" : "bg-current opacity-25"
                            }`}
                          />
                          <span className="truncate">
                            {item.sport === "Formula1"
                              ? `F1 · ${item.league_name}`
                              : `${item.home.short_code} – ${item.away.short_code}`}
                          </span>
                          {item.sport !== "Formula1" && (
                            <span className="text-[10.5px] opacity-60 shrink-0">
                              {item.league_name}
                            </span>
                          )}
                          {fav && (
                            <span className="text-amber-400 text-[10px]">★</span>
                          )}
                        </span>
                        <span className="tabular flex items-center gap-3 shrink-0">
                          <span>{scoreStr}</span>
                          <span className="text-[10.5px] w-11 text-right opacity-75">
                            {item.clock_display.split(" ")[0]}
                          </span>
                        </span>
                      </button>
                    );
                  })}
                </div>
              </>
            )}
          </motion.div>
        )}

        {tab === "favorites" && (
          <motion.div
            key="tab-favorites"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16 }}
            className="space-y-3.5"
          >
            {/* Top 10 Favorite Leagues (Show / Hide) */}
            <div>
              <div className="flex items-center justify-between text-[10px] uppercase tracking-[0.14em] dim mb-2">
                <span>Favorite Leagues</span>
                <span className="tabular">
                  {
                    visibleFavoriteLeagues.filter(
                      (id) => !config.hidden_favorite_leagues.includes(id),
                    ).length
                  }
                  /10
                </span>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {visibleFavoriteLeagues.map((id) => {
                  const shown = !config.hidden_favorite_leagues.includes(id);
                  return (
                    <button
                      key={id}
                      onClick={() => toggleHideFavLeague(id)}
                      className={`px-2.5 py-1 rounded-full text-[11px] transition flex items-center gap-1 ${
                        shown
                          ? "pill-on font-semibold"
                          : "pill dim opacity-50"
                      }`}
                    >
                      {shown && (
                        <span className="text-amber-400 text-[9.5px]">★</span>
                      )}
                      <span>{leagueLabelById(id)}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Top 10 Favorite Teams & Athletes (Show / Hide) */}
            <div className="pt-3 border-t hair">
              <div className="flex items-center justify-between text-[10px] uppercase tracking-[0.14em] dim mb-2">
                <span>Favorite Teams &amp; Athletes</span>
                <span className="tabular">
                  {
                    visibleFavoriteEntities.filter(
                      (e) => !config.hidden_favorite_entities.includes(e.code),
                    ).length
                  }
                  /10
                </span>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {visibleFavoriteEntities.map((d) => {
                  const shown = !config.hidden_favorite_entities.includes(
                    d.code,
                  );
                  return (
                    <button
                      key={d.code}
                      onClick={() => toggleHideFavEntity(d.code)}
                      className={`px-2.5 py-1 rounded-full flex items-center gap-1.5 text-[11px] transition ${
                        shown
                          ? "pill-on font-semibold"
                          : "pill dim opacity-50"
                      }`}
                    >
                      <span
                        className="h-2 w-2 rounded-full"
                        style={{ backgroundColor: d.color }}
                      />
                      <span>{d.name}</span>
                    </button>
                  );
                })}
              </div>

              <div className="mt-3 text-[10.5px] dim flex items-center justify-between">
                <span>Tap to show or hide in Live feed</span>
                <button
                  onClick={() => {
                    setTab("settings");
                    setSettingsSub("sports");
                  }}
                  className="underline decoration-current/30 hover:decoration-current font-medium"
                >
                  Manage in Settings →
                </button>
              </div>
            </div>
          </motion.div>
        )}

        {tab === "settings" && (
          <motion.div
            key="tab-settings"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16 }}
            className="space-y-2.5 text-[11.5px]"
          >
            {/* Sub-switch: General & Glass | Sports & Favorites */}
            <div className="flex gap-1 p-0.5 rounded-xl pill">
              <button
                onClick={() => setSettingsSub("general")}
                className={`flex-1 py-1 rounded-lg text-[11px] font-semibold transition ${
                  settingsSub === "general" ? "pill-on" : "dim"
                }`}
              >
                General &amp; Glass
              </button>
              <button
                onClick={() => setSettingsSub("sports")}
                className={`flex-1 py-1 rounded-lg text-[11px] font-semibold transition ${
                  settingsSub === "sports" ? "pill-on" : "dim"
                }`}
              >
                Sports &amp; Favorites
              </button>
            </div>

            {settingsSub === "general" ? (
              <>
                <div className="grid grid-cols-2 gap-2.5 pb-2.5 border-b hair">
                  <div className="space-y-1">
                    <div className="text-[10px] uppercase tracking-[0.14em] dim">
                      Glass Theme
                    </div>
                    <div className="flex gap-1">
                      {(["Dark", "Light"] as const).map((mode) => (
                        <button
                          key={mode}
                          onClick={() =>
                            onUpdateConfig({ ...config, theme: mode })
                          }
                          className={`flex-1 py-1 rounded-lg text-[11px] font-semibold transition ${
                            config.theme === mode ? "pill-on" : "pill dim"
                          }`}
                        >
                          {mode}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="space-y-1">
                    <div className="text-[10px] uppercase tracking-[0.14em] dim">
                      Updates · v0.2.0
                    </div>
                    {updateResult?.has_update ? (
                      <button
                        onClick={() =>
                          void openExternalUrl(updateResult.release_url)
                        }
                        className="w-full py-1 px-2 rounded-lg text-[11px] font-semibold bg-sky-500/20 text-sky-300 border border-sky-400/30 transition"
                      >
                        v{updateResult.latest_version} Available ↗
                      </button>
                    ) : (
                      <button
                        onClick={() => void handleCheckUpdates()}
                        disabled={checkingUpdate}
                        className={`w-full py-1 px-2 rounded-lg text-[11px] font-semibold transition ${
                          updateResult && !updateResult.error
                            ? "bg-emerald-500/20 text-emerald-400 border border-emerald-400/30"
                            : "pill"
                        }`}
                      >
                        {checkingUpdate
                          ? "Checking GitHub..."
                          : updateResult?.error
                            ? "Retry Update Check"
                            : updateResult
                              ? `✓ Up to date (v${updateResult.current_version})`
                              : "Check for Updates"}
                      </button>
                    )}
                  </div>
                </div>

                {/* Slim 5px Apple Editorial Glass Sliders */}
                <div className="space-y-2.5 pb-2.5 border-b hair">
                  <div className="space-y-1">
                    <div className="flex justify-between">
                      <span className="dim text-[11px]">Frosted Blur</span>
                      <span className="font-mono tabular text-[11px]">
                        {config.glass_blur}px
                      </span>
                    </div>
                    <input
                      type="range"
                      min={0}
                      max={44}
                      value={config.glass_blur}
                      style={{ "--pct": blurPct } as CSSProperties}
                      onChange={(e) =>
                        onUpdateConfig({
                          ...config,
                          glass_blur: Number(e.target.value),
                        })
                      }
                      className="glass-slider"
                    />
                  </div>

                  <div className="space-y-1">
                    <div className="flex justify-between">
                      <span className="dim text-[11px]">Glass Opacity</span>
                      <span className="font-mono tabular text-[11px]">
                        {Math.round(config.glass_opacity * 100)}%
                      </span>
                    </div>
                    <input
                      type="range"
                      min={35}
                      max={88}
                      value={Math.round(config.glass_opacity * 100)}
                      style={{ "--pct": opPct } as CSSProperties}
                      onChange={(e) =>
                        onUpdateConfig({
                          ...config,
                          glass_opacity: Number(e.target.value) / 100,
                        })
                      }
                      className="glass-slider"
                    />
                  </div>
                </div>

                {/* Behavior + Quit */}
                <div className="flex items-center justify-between">
                  <span className="dim">Auto-expand on hover</span>
                  <button
                    onClick={() =>
                      onUpdateConfig({
                        ...config,
                        hover_to_expand: !config.hover_to_expand,
                      })
                    }
                    className={`w-9 h-5 rounded-full p-0.5 transition flex items-center ${
                      config.hover_to_expand
                        ? "bg-emerald-400/90 justify-end"
                        : "pill justify-start"
                    }`}
                  >
                    <span className="w-4 h-4 rounded-full bg-white shadow-sm block" />
                  </button>
                </div>

                <div className="flex items-center justify-between">
                  <span className="dim">Auto-cycle live</span>
                  <div className="flex items-center gap-1">
                    {[0, 12, 25].map((secs) => (
                      <button
                        key={secs}
                        onClick={() =>
                          onUpdateConfig({ ...config, auto_cycle_secs: secs })
                        }
                        className={`px-2 py-0.5 rounded-md text-[10.5px] font-semibold transition ${
                          config.auto_cycle_secs === secs
                            ? "pill-on"
                            : "pill dim"
                        }`}
                      >
                        {secs === 0 ? "Off" : `${secs}s`}
                      </button>
                    ))}
                    <button
                      onClick={onQuit}
                      className="ml-1.5 px-2 py-0.5 rounded-md text-[10.5px] font-semibold bg-rose-500/20 text-rose-300 border border-rose-500/30 flex items-center gap-1 transition"
                      title="Quit NotchScore"
                    >
                      <Power className="w-2.5 h-2.5" />
                      <span>Quit</span>
                    </button>
                  </div>
                </div>
              </>
            ) : (
              /* Sports, Leagues & Team/Athlete Search */
              <div className="space-y-2.5">
                <div className="flex flex-wrap gap-1">
                  {ALL_SPORTS.map((sp) => {
                    const on = config.enabled_sports.includes(sp);
                    return (
                      <button
                        key={sp}
                        onClick={() => toggleSport(sp)}
                        className={`px-2 py-0.5 rounded-full text-[10.5px] transition flex items-center gap-1 ${
                          on ? "pill-on font-semibold" : "pill dim opacity-55"
                        }`}
                      >
                        <span
                          className={`w-1.5 h-1.5 rounded-full ${
                            on ? "bg-emerald-400" : "bg-current opacity-25"
                          }`}
                        />
                        <span>{sportLabel(sp)}</span>
                      </button>
                    );
                  })}
                </div>

                <div className="pt-2 border-t hair">
                  <div className="text-[10px] uppercase tracking-[0.14em] dim mb-1.5">
                    Active Leagues &amp; Tournaments
                  </div>
                  <div className="flex flex-wrap gap-1 max-h-[60px] overflow-y-auto">
                    {LEAGUE_CATALOG.map((l) => {
                      const on = config.enabled_leagues.includes(l.id);
                      return (
                        <button
                          key={l.id}
                          onClick={() => toggleEnabledLeague(l.id)}
                          className={`px-2 py-0.5 rounded-full text-[10px] transition ${
                            on
                              ? "pill-on font-semibold"
                              : "pill dim opacity-50"
                          }`}
                        >
                          {l.label}
                        </button>
                      );
                    })}
                  </div>
                </div>

                <div className="pt-2 border-t hair space-y-1.5">
                  <div className="flex items-center justify-between text-[10px] uppercase tracking-[0.14em] dim">
                    <span>Search Teams &amp; Athletes</span>
                    <span className="tabular">
                      {config.favorite_entities.length}/10
                    </span>
                  </div>
                  <div className="relative">
                    <Search className="w-3 h-3 dim absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                    <input
                      type="text"
                      value={search}
                      onChange={(e) => setSearch(e.target.value)}
                      placeholder="Search team or athlete (Lakers, Verstappen...)"
                      className="g-input w-full rounded-xl pl-7 pr-7 py-1 text-[11px] outline-none"
                    />
                    {search && (
                      <button
                        onClick={() => setSearch("")}
                        className="absolute right-2 top-1/2 -translate-y-1/2 dim"
                      >
                        <X className="w-3 h-3" />
                      </button>
                    )}
                  </div>
                  {search.trim() && (
                    <div className="divide-y hair-soft max-h-[82px] overflow-y-auto">
                      {searchResults.length > 0 ? (
                        searchResults.map((d) => {
                          const on = config.favorite_entities.includes(d.code);
                          return (
                            <button
                              key={d.code}
                              onClick={() => toggleFavEntity(d.code)}
                              className="w-full py-1 flex items-center justify-between text-[11px]"
                            >
                              <span className="flex items-center gap-1.5">
                                <span
                                  className="h-1.5 w-1.5 rounded-full"
                                  style={{ backgroundColor: d.color }}
                                />
                                <span>{d.name}</span>
                                <span className="text-[9.5px] dim">
                                  {sportLabel(d.sport)}
                                </span>
                              </span>
                              <span
                                className={`text-[10.5px] ${
                                  on ? "text-amber-400" : "dim"
                                }`}
                              >
                                {on ? "★ Added" : "+ Add"}
                              </span>
                            </button>
                          );
                        })
                      ) : (
                        <div className="py-1.5 text-center text-[10.5px] dim">
                          No matching team or athlete
                        </div>
                      )}
                    </div>
                  )}
                </div>
              </div>
            )}
          </motion.div>
        )}

        {tab === "about" && (
          <motion.div
            key="tab-about"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16 }}
            className="space-y-2.5 text-[11.5px] leading-relaxed"
          >
            <div className="flex items-center justify-between">
              <div>
                <div className="text-[14px] font-bold tracking-tight">
                  NotchScore{" "}
                  <span className="text-[11px] font-mono font-normal dim">
                    v0.2.0
                  </span>
                </div>
                <div className="text-[11px] dim">
                  Minimal, distraction-free live sports notch for desktop.
                </div>
              </div>
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[9.5px] font-mono font-medium tracking-wider uppercase dim border hair pill">
                <span className="h-1.5 w-1.5 rounded-full bg-current opacity-50" />
                MIT
              </span>
            </div>

            <div className="py-2 border-y hair space-y-1.5 text-[11px]">
              <div className="flex items-start gap-2">
                <span className="text-emerald-400 font-bold">✓</span>
                <span className="dim">
                  <strong className="text-current">Zero Data Collection:</strong>{" "}
                  No analytics, no tracking, no accounts, and no API keys. All
                  preferences stay locally in your OS AppData folder.
                </span>
              </div>
              <div className="flex items-start gap-2">
                <span className="text-sky-400 font-bold">⚡</span>
                <span className="dim">
                  <strong className="text-current">Built With:</strong> Rust ·
                  Tauri v2 · React · TypeScript · Tailwind CSS · Framer Motion.
                </span>
              </div>
            </div>

            <div className="flex items-center justify-between text-[11px]">
              <div className="dim">
                Developer:{" "}
                <button
                  onClick={() => void openExternalUrl("https://berksemerci.com/")}
                  className="font-semibold underline decoration-current/30 hover:decoration-current"
                >
                  Berk Semerci
                </button>{" "}
                · 2026
              </div>
              <button
                onClick={() =>
                  void openExternalUrl(
                    "https://github.com/berksemerci/notch-score",
                  )
                }
                className="pill px-2.5 py-1 rounded-full text-[10.5px] font-semibold inline-flex items-center gap-1 transition"
              >
                <span>GitHub Repo</span>
                <ExternalLink className="w-2.5 h-2.5 opacity-70" />
              </button>
            </div>

            <div className="pt-1">
              <button
                onClick={() =>
                  void openExternalUrl("https://buymeacoffee.com/berksemerci")
                }
                className="w-full py-2 px-3 rounded-xl pill border hair flex items-center justify-center gap-2 font-medium text-[11.5px] transition"
              >
                <Coffee className="w-3.5 h-3.5 opacity-80" />
                <span>Buy Me a Coffee</span>
                <ExternalLink className="w-2.5 h-2.5 dim" />
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.div>
  );
}

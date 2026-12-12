import { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence } from "framer-motion";
import { CompactNotch } from "./components/CompactNotch";
import { EditorialDrawer } from "./components/EditorialDrawer";
import {
  DEFAULT_CONFIG,
  fetchInitialConfig,
  fetchInitialSnapshot,
  onSportsUpdate,
  onTrayAction,
  persistConfig,
  quitApplication,
  setNotchWindowSize,
  triggerRefresh,
} from "./lib/tauri";
import type { AppConfig, SportsSnapshot } from "./types";

const COMPACT_W = 296;
const COMPACT_H = 42;
const EXPANDED_W = 428;
const EXPANDED_H = 384;

export default function App() {
  const [config, setConfig] = useState<AppConfig>(DEFAULT_CONFIG);
  const [snapshot, setSnapshot] = useState<SportsSnapshot>({
    matches: [],
    updated_at: "--:--:--",
    status_note: "Connecting to Live API...",
  });
  const [expanded, setExpanded] = useState(false);
  const [selectedMatchId, setSelectedMatchId] = useState<string | null>(null);
  const [goalFlash, setGoalFlash] = useState(false);

  const lastScoresRef = useRef<Map<string, string>>(new Map());
  const collapseTimerRef = useRef<number | null>(null);

  useEffect(() => {
    document.documentElement.style.setProperty(
      "--glass-blur",
      `${config.glass_blur}px`,
    );
    document.documentElement.style.setProperty(
      "--glass-opacity",
      String(config.glass_opacity),
    );
  }, [config.glass_blur, config.glass_opacity]);

  useEffect(() => {
    let unlistenSports: (() => void) | null = null;
    let unlistenTray: (() => void) | null = null;

    const applySnapshot = (next: SportsSnapshot) => {
      let scored = false;
      for (const m of next.matches) {
        const sig = `${m.home.score}:${m.away.score}`;
        const prev = lastScoresRef.current.get(m.id);
        if (prev && prev !== sig) scored = true;
        lastScoresRef.current.set(m.id, sig);
      }
      if (scored) {
        setGoalFlash(true);
        window.setTimeout(() => setGoalFlash(false), 1600);
      }
      setSnapshot(next);
    };

    void fetchInitialConfig().then(setConfig);
    void fetchInitialSnapshot().then(applySnapshot);
    void onSportsUpdate(applySnapshot).then((fn) => {
      unlistenSports = fn;
    });
    void onTrayAction((action) => {
      if (action === "toggle_theme") {
        setConfig((prev) => {
          const next: AppConfig = {
            ...prev,
            theme: prev.theme === "Dark" ? "Light" : "Dark",
          };
          void persistConfig(next);
          return next;
        });
      }
    }).then((fn) => {
      unlistenTray = fn;
    });

    return () => {
      unlistenSports?.();
      unlistenTray?.();
    };
  }, []);

  // Resize window smoothly around animated Framer Motion spring morph
  useEffect(() => {
    if (expanded) {
      void setNotchWindowSize(EXPANDED_W, EXPANDED_H);
    } else {
      const t = window.setTimeout(() => {
        void setNotchWindowSize(COMPACT_W, COMPACT_H);
      }, 320);
      return () => window.clearTimeout(t);
    }
  }, [expanded]);

  // Filter active ongoing matches by user's visible Favorites & Settings
  const activeMatches = useMemo(() => {
    const visible = snapshot.matches.filter(
      (m) =>
        (m.status === "Live" || m.status === "Halftime") &&
        !config.hidden_favorite_leagues.includes(m.league_id),
    );
    // Prioritize matches involving non-hidden favorite teams/athletes
    const activeFavEntities = new Set(
      config.favorite_entities.filter(
        (c) => !config.hidden_favorite_entities.includes(c),
      ),
    );
    return [...visible].sort((a, b) => {
      const aFav =
        activeFavEntities.has(a.home.short_code) ||
        activeFavEntities.has(a.away.short_code);
      const bFav =
        activeFavEntities.has(b.home.short_code) ||
        activeFavEntities.has(b.away.short_code);
      return Number(bFav) - Number(aFav);
    });
  }, [
    snapshot.matches,
    config.hidden_favorite_leagues,
    config.favorite_entities,
    config.hidden_favorite_entities,
  ]);

  // Auto-cycle live matches while collapsed
  useEffect(() => {
    if (expanded || config.auto_cycle_secs <= 0 || activeMatches.length <= 1) {
      return;
    }
    const id = window.setInterval(() => {
      setSelectedMatchId((cur) => {
        const idx = activeMatches.findIndex((m) => m.id === cur);
        return activeMatches[(idx + 1) % activeMatches.length]?.id ?? null;
      });
    }, config.auto_cycle_secs * 1000);
    return () => window.clearInterval(id);
  }, [expanded, config.auto_cycle_secs, activeMatches]);

  const featured = useMemo(() => {
    if (selectedMatchId) {
      const found = activeMatches.find((m) => m.id === selectedMatchId);
      if (found) return found;
    }
    return activeMatches[0] ?? null;
  }, [activeMatches, selectedMatchId]);

  const glassClass = config.theme === "Light" ? "glass-light" : "glass-dark";

  const updateConfig = (next: AppConfig) => {
    setConfig(next);
    void persistConfig(next);
  };

  const handleMouseEnter = () => {
    if (collapseTimerRef.current) {
      window.clearTimeout(collapseTimerRef.current);
      collapseTimerRef.current = null;
    }
    if (config.hover_to_expand && !expanded) {
      setExpanded(true);
    }
  };

  const handleMouseLeave = () => {
    collapseTimerRef.current = window.setTimeout(() => {
      setExpanded(false);
    }, 360);
  };

  const cycleNext = () => {
    if (activeMatches.length <= 1) return;
    const idx = activeMatches.findIndex((m) => m.id === featured?.id);
    setSelectedMatchId(activeMatches[(idx + 1) % activeMatches.length].id);
  };

  return (
    <div
      className="w-full h-full flex justify-center items-start bg-transparent"
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
    >
      <AnimatePresence mode="wait">
        {expanded ? (
          <EditorialDrawer
            key="editorial"
            glassClass={glassClass}
            config={config}
            matches={activeMatches}
            featured={featured}
            updatedAt={snapshot.updated_at}
            statusNote={snapshot.status_note}
            onUpdateConfig={updateConfig}
            onSelectMatch={setSelectedMatchId}
            onRefresh={() => void triggerRefresh()}
            onCollapse={() => setExpanded(false)}
            onQuit={() => void quitApplication()}
          />
        ) : (
          <CompactNotch
            key="compact"
            match={featured}
            liveCount={activeMatches.length}
            glassClass={glassClass}
            goalFlash={goalFlash}
            onExpand={() => setExpanded(true)}
            onNextMatch={cycleNext}
          />
        )}
      </AnimatePresence>
    </div>
  );
}

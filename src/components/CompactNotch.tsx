import { motion } from "framer-motion";
import { rgbCss, sportAccent, type SportMatch } from "../types";

interface CompactNotchProps {
  match: SportMatch | null;
  liveCount: number;
  glassClass: string;
  goalFlash: boolean;
  onExpand: () => void;
  onNextMatch: () => void;
}

/**
 * Horizon Wing compact notch pill — flush at y = 0, flat top edge, rounded bottom.
 */
export function CompactNotch({
  match,
  liveCount,
  glassClass,
  goalFlash,
  onExpand,
  onNextMatch,
}: CompactNotchProps) {
  return (
    <motion.div
      layoutId="notch-shell"
      initial={{ opacity: 0, y: -10, scale: 0.96 }}
      animate={{
        opacity: 1,
        y: 0,
        scale: goalFlash ? 1.03 : 1,
      }}
      exit={{ opacity: 0, y: -6, scale: 0.96 }}
      transition={{ type: "spring", stiffness: 380, damping: 39, mass: 1 }}
      onClick={onExpand}
      onContextMenu={(e) => {
        e.preventDefault();
        onNextMatch();
      }}
      className={`${glassClass} cursor-pointer w-[280px] h-[34px] rounded-b-[18px] px-4 flex items-center justify-between gap-2`}
      style={
        goalFlash && match
          ? {
              boxShadow: `0 0 26px 2px ${sportAccent(match.sport)}66, 0 14px 34px rgba(0,0,0,0.5)`,
            }
          : undefined
      }
    >
      {!match ? (
        <div className="w-full flex items-center justify-center gap-2 text-[11.5px] font-medium dim">
          <span className="h-2 w-2 rounded-full bg-sky-400 animate-pulse" />
          <span>NotchScore · No active events</span>
        </div>
      ) : match.sport === "Formula1" && match.f1_standings.length > 0 ? (
        <>
          <div className="flex items-center gap-2">
            <span className="relative flex h-2 w-2">
              <span className="live-pulse-ring absolute inset-0 rounded-full bg-rose-500" />
              <span className="relative h-2 w-2 rounded-full bg-rose-500" />
            </span>
            <span className="text-[11px] font-bold text-rose-400">F1</span>
          </div>
          <div className="flex items-center gap-1.5 text-[11px] font-semibold">
            {match.f1_standings.slice(0, 3).map(([pos, driver, rgb], i) => (
              <span key={pos} className="inline-flex items-center gap-1">
                {i > 0 && <span className="dim">·</span>}
                <span
                  className="h-1.5 w-1.5 rounded-full"
                  style={{ backgroundColor: rgbCss(rgb) }}
                />
                <span>{driver}</span>
              </span>
            ))}
          </div>
          <span className="text-[10.5px] font-semibold tabular dim">
            {match.clock_display}
          </span>
        </>
      ) : (
        <>
          <div className="flex items-center gap-1.5 min-w-0">
            <span className="relative flex h-2 w-2 shrink-0">
              <span className="live-pulse-ring absolute inset-0 rounded-full bg-rose-500" />
              <span className="relative h-2 w-2 rounded-full bg-rose-500" />
            </span>
            {liveCount > 1 && (
              <span className="text-[10px] font-medium dim tabular">
                +{liveCount - 1}
              </span>
            )}
            <span
              className="h-2 w-2 rounded-full shrink-0"
              style={{ backgroundColor: rgbCss(match.home.color_rgb) }}
            />
            <span className="text-[12px] font-bold tracking-tight">
              {match.home.short_code}
            </span>
          </div>

          <div className="text-[13px] font-bold tabular tracking-tight shrink-0">
            {match.sport === "Tennis"
              ? `${match.home.score.split(" ").pop() ?? "-"} – ${match.away.score.split(" ").pop() ?? "-"}`
              : `${match.home.score} – ${match.away.score}`}
          </div>

          <div className="flex items-center gap-1.5 min-w-0">
            <span className="text-[12px] font-bold tracking-tight">
              {match.away.short_code}
            </span>
            <span
              className="h-2 w-2 rounded-full shrink-0"
              style={{ backgroundColor: rgbCss(match.away.color_rgb) }}
            />
            <span
              className="text-[10.5px] font-semibold tabular shrink-0"
              style={{ color: sportAccent(match.sport) }}
            >
              {match.clock_display.split(" ")[0]}
            </span>
          </div>
        </>
      )}
    </motion.div>
  );
}

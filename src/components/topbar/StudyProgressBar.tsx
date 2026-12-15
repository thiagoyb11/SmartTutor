import { motion } from "motion/react";
import type { StudyProgress } from "../../types";
import { resorte } from "../ui/animacion";

export function StudyProgressBar({ progress }: { progress: StudyProgress }) {
  return (
    <div className="flex items-center gap-2.5 whitespace-nowrap text-[13px] text-ink-muted">
      <div role="progressbar" aria-valuenow={progress.pct} aria-valuemin={0} aria-valuemax={100} aria-label="Progreso de estudio"
        className="h-1.5 w-40 overflow-hidden rounded-full bg-track">
        <motion.div className="h-full rounded-full bg-chart-blue" initial={false} animate={{ width: `${progress.pct}%` }} transition={resorte} />
      </div>
      <span><b className="font-semibold text-ink">{progress.pct}%</b> · quedan {progress.remainingLabel}</span>
    </div>
  );
}

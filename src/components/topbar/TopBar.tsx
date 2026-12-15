import { motion } from "motion/react";
import type { DailyReviews, StudyProgress } from "../../types";
import { resorte } from "../ui/animacion";
import { Breadcrumb } from "./Breadcrumb";
import { DailyGoalIndicator } from "./DailyGoalIndicator";
import { StudyProgressBar } from "./StudyProgressBar";

/**
 * Siempre en un renglón. Al angostarse, se oculta primero DailyGoalIndicator y después StudyProgressBar.
 * Usa container queries (@container): los cortes miden el ancho de la barra, no el de la ventana.
 */
export function TopBar({ crumbs, progress, reviews, debajoDeLosBotones }: {
  crumbs: string[];
  /** Con la barra lateral oculta, la TopBar queda bajo los semáforos y el botón de la barra. */
  debajoDeLosBotones: boolean;
  /** Solo con un plan de estudio; `null` los oculta. */
  progress: StudyProgress | null;
  reviews: DailyReviews | null;
}) {
  return (
    <motion.header data-tauri-drag-region initial={false} animate={{ paddingLeft: debajoDeLosBotones ? 165 : 28 }} transition={resorte}
      className="@container flex h-[44px] shrink-0 items-center gap-4 border-b border-line pr-7">
      <Breadcrumb items={crumbs} />
      <div className="ml-auto flex shrink-0 items-center gap-4">
        {progress && <div className="hidden @[720px]:block"><StudyProgressBar progress={progress} /></div>}
        {reviews && <div className="hidden @[960px]:block"><DailyGoalIndicator reviews={reviews} /></div>}
      </div>
    </motion.header>
  );
}

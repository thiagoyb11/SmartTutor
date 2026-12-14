import type { DailyReviews, StudyProgress } from "../../types";
import { Breadcrumb } from "./Breadcrumb";
import { DailyGoalIndicator } from "./DailyGoalIndicator";
import { StudyProgressBar } from "./StudyProgressBar";

/**
 * Siempre en un renglón. Al angostarse, se oculta primero DailyGoalIndicator y después StudyProgressBar.
 * Usa container queries (@container): los cortes miden el ancho de la barra, no el de la ventana.
 */
export function TopBar({ crumbs, progress, reviews }: {
  crumbs: string[];
  /** Solo con un plan de estudio; `null` los oculta. */
  progress: StudyProgress | null;
  reviews: DailyReviews | null;
}) {
  return (
    <header data-tauri-drag-region className="@container flex h-[61px] shrink-0 items-center gap-4 border-b border-line px-7">
      <Breadcrumb items={crumbs} />
      <div className="ml-auto flex shrink-0 items-center gap-4">
        {progress && <div className="hidden @[720px]:block"><StudyProgressBar progress={progress} /></div>}
        {reviews && <div className="hidden @[960px]:block"><DailyGoalIndicator reviews={reviews} /></div>}
      </div>
    </header>
  );
}

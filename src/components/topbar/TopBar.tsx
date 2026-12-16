import { motion } from "motion/react";
import type { DailyReviews } from "../../types";
import { BotonTutor } from "../chat/BotonTutor";
import { resorte } from "../ui/animacion";
import { Breadcrumb } from "./Breadcrumb";
import { DailyGoalIndicator } from "./DailyGoalIndicator";

/**
 * Siempre en un renglón. Al angostarse, se oculta DailyGoalIndicator.
 * Usa container queries (@container): los cortes miden el ancho de la barra, no el de la ventana.
 */
export function TopBar({ crumbs, reviews, debajoDeLosBotones, tutor }: {
  crumbs: string[];
  /** Con la barra lateral oculta, la TopBar queda bajo los semáforos y el botón de la barra. */
  debajoDeLosBotones: boolean;
  /** Solo con un plan de estudio; `null` lo oculta. */
  reviews: DailyReviews | null;
  /** Botón del chat; solo dentro de una unidad, donde existe el tutor. */
  tutor: { visible: boolean; alternar: () => void } | null;
}) {
  return (
    <motion.header data-tauri-drag-region initial={false} animate={{ paddingLeft: debajoDeLosBotones ? 165 : 28 }} transition={resorte}
      className="@container flex h-[44px] shrink-0 items-center gap-4 border-b border-line pr-4">
      <Breadcrumb items={crumbs} />
      <div className="ml-auto flex shrink-0 items-center gap-4">
        {reviews && <div className="hidden @[960px]:block"><DailyGoalIndicator reviews={reviews} /></div>}
        {tutor && <BotonTutor visible={tutor.visible} onAlternar={tutor.alternar} />}
      </div>
    </motion.header>
  );
}

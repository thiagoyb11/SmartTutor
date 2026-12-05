import type { DailyReviews } from "../../types";

/** Repasos espaciados de hoy: hechos / vencidos. Lo calcula el motor, no el agente. */
export function DailyGoalIndicator({ reviews }: { reviews: DailyReviews }) {
  const complete = reviews.done >= reviews.total;
  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap rounded-full border border-line bg-surface px-2.5 py-[5px] text-[13px] text-ink-muted">
      <span aria-hidden="true" className={`size-2 rounded-full ${complete ? "bg-chart-blue" : "bg-[#f2c94c]"}`} />
      Repasos de hoy <b className="font-semibold text-ink">{reviews.done}/{reviews.total}</b>
    </div>
  );
}

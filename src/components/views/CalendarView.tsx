import type { ReactNode } from "react";
import type { CalendarEntry } from "../../types";

const weekdays = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];

/** Mes con los repasos que vencen cada día y la fecha de examen (datos deterministas del motor). */
export function CalendarView({ title, firstWeekday, days, today, entries, nav }: {
  title: string;
  /** Controles para cambiar de mes, junto a la leyenda. */
  nav?: ReactNode;
  firstWeekday: number;
  days: number;
  today: number;
  entries: CalendarEntry[];
}) {
  const byDay = new Map(entries.map((e) => [e.day, e]));
  const cells = Array.from({ length: Math.ceil((firstWeekday + days) / 7) * 7 }, (_, i) => i - firstWeekday + 1);

  return (
    <div>
      <div className="mb-[18px] flex flex-wrap items-baseline justify-between gap-2">
        <h1 className="text-[26px] font-bold">{title}</h1>
        <div className="flex flex-wrap items-center gap-4 text-[13px] text-ink-muted">
          <span className="flex items-center gap-1.5"><span className="size-2 rounded-[2px] bg-chart-pink" />Repasos que vencen</span>
          <span className="flex items-center gap-1.5"><span className="size-2 rounded-[2px] bg-ink" />Examen</span>
          {nav}
        </div>
      </div>
      <div className="mb-2 grid grid-cols-7 gap-2 text-xs text-ink-faint">
        {weekdays.map((w) => <span key={w}>{w}</span>)}
      </div>
      <div className="grid grid-cols-7 gap-2">
        {cells.map((n) => {
          if (n < 1 || n > days) return <div key={n} />;
          const e = byDay.get(n);
          return (
            <div key={n} className={`flex min-h-[84px] flex-col gap-1.5 rounded-xl px-2.5 py-2 ${e?.exam ? "bg-ink text-white" : "bg-surface shadow-card"} ${n === today ? "outline-[1.5px] outline-chart-blue" : ""}`}>
              <span className="text-[13px] font-semibold">{n}</span>
              {e?.exam && <span className="text-xs font-semibold">{e.exam}</span>}
              {e?.reviews && (
                <span className="self-start rounded-md bg-review-bg px-1.5 py-0.5 text-[11.5px] text-review-ink">
                  {e.reviews} {e.reviews === 1 ? "repaso" : "repasos"}
                </span>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

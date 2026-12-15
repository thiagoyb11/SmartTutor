import type { ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import { transicion } from "../ui/animacion";

/** Como el cambio de escritorio de macOS: rápido al principio, sin rebote. */
const deslizar = { type: "spring", bounce: 0, duration: 0.45 } as const;
import type { CalendarEntry } from "../../types";

const weekdays = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];

/** Mes con los repasos que vencen cada día y la fecha de examen (datos deterministas del motor). */
export function CalendarView({ title, firstWeekday, days, today, entries, nav, direccion = 1 }: {
  title: string;
  /** 1 si se avanzó de mes, -1 si se retrocedió: de qué lado entra la grilla nueva. */
  direccion?: 1 | -1;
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
        <AnimatePresence mode="wait" initial={false}>
          <motion.h1 key={title} className="text-[26px] font-bold"
            initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ ...transicion, duration: 0.12 }}>
            {title}
          </motion.h1>
        </AnimatePresence>
        <div className="flex flex-wrap items-center gap-4 text-[13px] text-ink-muted">
          <span className="flex items-center gap-1.5"><span className="size-2 rounded-[2px] bg-chart-pink" />Repasos que vencen</span>
          <span className="flex items-center gap-1.5"><span className="size-2 rounded-[2px] bg-ink" />Examen</span>
          {nav}
        </div>
      </div>
      <div className="mb-2 grid grid-cols-7 gap-2 text-xs text-ink-faint">
        {weekdays.map((w) => <span key={w}>{w}</span>)}
      </div>
      {/* Solo la grilla se desliza: el mes que se va sale por un costado mientras el nuevo entra por el otro. */}
      <div className="relative -mx-2 overflow-hidden px-2 pb-2">
      <AnimatePresence mode="popLayout" initial={false} custom={direccion}>
      <motion.div key={title} custom={direccion} transition={deslizar}
        variants={{
          entra: (d: number) => ({ x: `${d * 100}%` }),
          quieta: { x: 0 },
          sale: (d: number) => ({ x: `${-d * 100}%` }),
        }}
        initial="entra" animate="quieta" exit="sale"
        // Sin eventos del puntero: WebKit manda la rueda al último elemento que quedó bajo el
        // cursor, y la grilla que sale se borra. Así el destino es el contenedor, que no cambia,
        // y el gesto de dos dedos funciona varias veces seguidas sin hacer clic.
        // HU-39 (clic en un examen) tiene que mantener esto: por ejemplo, con un overlay de clics.
        className="pointer-events-none grid grid-cols-7 gap-2">
        {cells.map((n) => {
          if (n < 1 || n > days) return <div key={n} />;
          const e = byDay.get(n);
          return (
            <div key={n} className={`flex min-h-[84px] flex-col gap-1.5 rounded-xl px-2.5 py-2 ${n === today
              // Hoy: el degradado del logo (gana aunque haya examen).
              ? "bg-linear-to-br from-[#2563EB] to-[#1D4ED8] text-white shadow-card"
              : e?.exam ? "bg-ink text-white" : "bg-surface shadow-card"}`}
              aria-current={n === today ? "date" : undefined}>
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
      </motion.div>
      </AnimatePresence>
      </div>
    </div>
  );
}

import { useState } from "react";
import type { StudyDay } from "../../types";
import { SegmentedControl } from "../ui/SegmentedControl";

type Range = "7d" | "2w" | "1m" | "all";
const PX_PER_MIN = 3.6;

const legend = [
  { label: "Lectura", color: "bg-chart-blue" },
  { label: "Cuestionarios", color: "bg-chart-yellow" },
  { label: "Repasos", color: "bg-chart-pink" },
];

/** Barras apiladas: minutos de lectura, cuestionarios y repasos por día. */
export function StudyTimeChart({ days }: { days: StudyDay[] }) {
  const [range, setRange] = useState<Range>("2w");
  const shown = range === "7d" ? days.slice(-7) : days;

  return (
    <div>
      <div className="mt-[18px] mb-2 flex flex-wrap items-center justify-between gap-3">
        <SegmentedControl label="Rango" value={range} onChange={setRange}
          options={[{ value: "7d", label: "7D" }, { value: "2w", label: "2S" }, { value: "1m", label: "1M" }, { value: "all", label: "Todo" }]} />
        <div className="flex flex-wrap gap-[18px] text-[13px] text-ink-muted">
          {legend.map((l) => (
            <span key={l.label} className="flex items-center gap-1.5"><span className={`size-2 rounded-[2px] ${l.color}`} />{l.label}</span>
          ))}
        </div>
      </div>
      <div className="relative flex h-[220px] items-end gap-3.5 border-b border-line pr-1 pl-[30px]"
        style={{ background: "repeating-linear-gradient(180deg, transparent 0 54px, var(--color-line) 54px 55px)" }}>
        <span className="absolute -top-1.5 left-0 text-xs text-ink-faint">60′</span>
        <span className="absolute top-[104px] left-0 text-xs text-ink-faint">30′</span>
        {shown.map((d, i) => {
          const segments = [
            { min: d.reviewMin, color: "bg-chart-pink" },
            { min: d.quizMin, color: "bg-chart-yellow" },
            { min: d.readingMin, color: "bg-chart-blue" },
          ].filter((s) => s.min > 0);
          return (
            <div key={i} title={`${d.readingMin + d.quizMin + d.reviewMin} min`} className="flex max-w-7 flex-1 flex-col justify-end">
              {segments.map((s, j) => (
                <div key={j} className={`${s.color} ${j === 0 ? "rounded-t" : ""}`} style={{ height: s.min * PX_PER_MIN }} />
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}

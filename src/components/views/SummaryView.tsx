import type { ReactNode } from "react";
import type { StatCardData, StudyDay } from "../../types";
import { StatCard } from "../ui/StatCard";
import { StudyTimeChart } from "./StudyTimeChart";

export function SummaryView({ stats, days, children }: { stats: StatCardData[]; days: StudyDay[]; children?: ReactNode }) {
  const totalMin = days.reduce((acc, d) => acc + d.readingMin + d.quizMin + d.reviewMin, 0);
  const sessions = days.filter((d) => d.readingMin + d.quizMin + d.reviewMin > 0).length;
  return (
    <div>
      <h1 className="mb-5 text-[26px] font-bold">Resumen</h1>
      <div className="grid grid-cols-2 gap-4 min-[1401px]:grid-cols-4">
        {stats.map((s) => <StatCard key={s.label} {...s} />)}
      </div>
      <div className="-mx-9 my-8 h-px bg-line" />
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-[22px] font-bold">Tiempo de estudio</h2>
        <span className="text-[13px] text-ink-muted">{sessions} sesiones · {Math.floor(totalMin / 60)} h {totalMin % 60} min</span>
      </div>
      <StudyTimeChart days={days} />
      {children}
    </div>
  );
}

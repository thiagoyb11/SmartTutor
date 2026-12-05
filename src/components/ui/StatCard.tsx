import type { StatCardData } from "../../types";
import { Badge } from "./Badge";

export function StatCard({ label, value, caption, tone = "default" }: StatCardData) {
  return (
    <div className="rounded-card bg-surface px-5 py-[18px] shadow-card">
      <div className="text-sm text-ink-muted">{label}</div>
      <div className="mt-3.5 mb-2 text-[34px] font-bold tracking-tight">{value}</div>
      {tone === "alert" ? <Badge>{caption}</Badge> : <span className="text-sm text-ink-accent">{caption}</span>}
    </div>
  );
}

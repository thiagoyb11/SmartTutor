import type { Materia, SubtopicStatus, ViewId } from "../../types";
import { Badge } from "../ui/Badge";
import { Icon } from "../ui/Icon";
import { SidebarGroup } from "./SidebarGroup";
import { SidebarItem } from "./SidebarItem";
import { SidebarSearch } from "./SidebarSearch";
import { SidebarSectionLabel } from "./SidebarSectionLabel";

const statusDot: Record<SubtopicStatus, string> = {
  done: "bg-chart-blue",
  inProgress: "bg-surface border-2 border-chart-blue",
  pending: "border-[1.5px] border-ink-faint/60",
  debt: "bg-warn",
};

const statusLabel: Record<SubtopicStatus, string> = {
  done: "aprobado", inProgress: "en curso", pending: "pendiente", debt: "aprobado con deuda",
};

export function Sidebar({ materias, view, activeLectura, pendingReviews, locked, onNavigate, onOpenLectura, onOpenSettings }: {
  materias: Materia[];
  view: ViewId;
  activeLectura: string | null;
  pendingReviews: number;
  /** Durante un cuestionario no se puede navegar (para no consultar la lectura). */
  locked: boolean;
  onNavigate: (view: ViewId) => void;
  onOpenLectura: (id: string) => void;
  onOpenSettings: () => void;
}) {
  return (
    <aside className="relative flex w-[272px] shrink-0 flex-col gap-1 border-r border-line bg-sidebar px-4 pb-4">
      {/* Zona para arrastrar la ventana; los semáforos de macOS se dibujan encima. */}
      <div data-tauri-drag-region className="h-12 shrink-0" />
      <SidebarSearch />
      <SidebarItem label="Hoy" icon="check" active={false} onClick={() => onNavigate("summary")}
        trailing={pendingReviews > 0 && <Badge variant="count" label={`${pendingReviews} repasos pendientes`}>{pendingReviews}</Badge>} />
      <SidebarItem label="Calendario" icon="calendar" active={view === "calendar"} onClick={() => onNavigate("calendar")} />

      <SidebarSectionLabel>Materias</SidebarSectionLabel>
      {materias.map((m, i) => (
        <SidebarGroup key={m.name} label={m.name} defaultOpen={i === 0}>
          <SidebarItem nested label="Resumen" active={view === "summary"} onClick={() => onNavigate("summary")} />
          {m.lecturas.map((l) => (
            <SidebarItem key={l.id} nested label={`${l.id} ${l.title}`}
              active={(view === "reading" || view === "quiz") && activeLectura === l.id}
              onClick={() => onOpenLectura(l.id)}
              leading={<span title={statusLabel[l.status]} className={`size-2 shrink-0 rounded-full ${statusDot[l.status]}`} />} />
          ))}
        </SidebarGroup>
      ))}

      <div className="mt-auto pt-2">
        <button onClick={onOpenSettings} aria-label="Configuración" title="Configuración"
          aria-current={view === "settings" ? "page" : undefined}
          className={`flex size-9 items-center justify-center rounded-[10px] ${view === "settings" ? "bg-surface text-ink shadow-pill" : "text-ink-muted hover:bg-white/50"}`}>
          <Icon name="settings" size={19} />
        </button>
      </div>

      {locked && (
        <div className="absolute inset-x-0 top-12 bottom-0 flex items-center justify-center bg-sidebar/85 p-6 text-center text-[13px] text-ink-muted">
          <div className="flex flex-col items-center gap-2">
            <Icon name="lock" size={22} />
            <p>Navegación bloqueada durante el cuestionario</p>
          </div>
        </div>
      )}
    </aside>
  );
}

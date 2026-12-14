import type { Unidad } from "../../api";
import type { ViewId } from "../../types";
import { Badge } from "../ui/Badge";
import { Icon } from "../ui/Icon";
import { SidebarGroup } from "./SidebarGroup";
import { SidebarItem } from "./SidebarItem";
import { SidebarSearch } from "./SidebarSearch";
import { SidebarSectionLabel } from "./SidebarSectionLabel";

export function Sidebar({ unidades, unidadActiva, view, pendingReviews, locked, onNavigate, onOpenUnidad, onAgregarUnidad, onOpenSettings }: {
  unidades: Unidad[];
  unidadActiva: string | null;
  view: ViewId;
  pendingReviews: number;
  /** Durante un cuestionario no se puede navegar (para no consultar la lectura). */
  locked: boolean;
  onNavigate: (view: ViewId) => void;
  onOpenUnidad: (id: string) => void;
  onAgregarUnidad: () => void;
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

      <SidebarSectionLabel action={
        <button onClick={onAgregarUnidad} aria-label="Agregar unidad de estudio" title="Agregar unidad de estudio"
          className="flex size-6 items-center justify-center rounded-[6px] text-ink-muted hover:bg-white/60 hover:text-ink">
          <Icon name="plus" size={15} strokeWidth={2} />
        </button>
      }>Unidades de estudio</SidebarSectionLabel>
      <div className="flex min-h-0 flex-col gap-1 overflow-y-auto">
        {unidades.length === 0 && <p className="px-2.5 text-[13px] text-ink-faint">Todavía no agregaste ninguna.</p>}
        {unidades.map((u) => (
          <SidebarGroup key={u.id} label={u.nombre} defaultOpen={u.id === unidadActiva}>
            <SidebarItem nested label="Resumen" active={view === "summary" && unidadActiva === u.id}
              onClick={() => onOpenUnidad(u.id)} />
          </SidebarGroup>
        ))}
      </div>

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

import type { Unidad } from "../../api";
import type { ViewId } from "../../types";
import { Badge } from "../ui/Badge";
import { Icon } from "../ui/Icon";
import { SidebarGroup } from "./SidebarGroup";
import { SidebarItem } from "./SidebarItem";
import { SidebarSearch } from "./SidebarSearch";
import { SidebarSectionLabel } from "./SidebarSectionLabel";

export function Sidebar({ modo, onEntrar, onSalir, unidades, unidadActiva, view, pendingReviews, locked, onNavigate, onOpenUnidad, onAgregarUnidad, onOpenSettings }: {
  /** Fija en su lugar, asomada encima del contenido u oculta (ver useBarraLateral). */
  modo: "fija" | "asomada" | "oculta";
  onEntrar: () => void;
  onSalir: () => void;
  unidades: Unidad[];
  unidadActiva: string | null;
  view: ViewId;
  pendingReviews: number;
  /** Motivo por el que no se puede navegar (cuestionario o inicialización), o `null`. */
  locked: string | null;
  onNavigate: (view: ViewId) => void;
  onOpenUnidad: (id: string) => void;
  onAgregarUnidad: () => void;
  onOpenSettings: () => void;
}) {
  return (
    <aside inert={modo === "oculta"} aria-hidden={modo === "oculta"}
      onMouseEnter={modo === "fija" ? undefined : onEntrar} onMouseLeave={modo === "fija" ? undefined : onSalir}
      className={`flex w-[272px] flex-col gap-1 bg-sidebar px-4 pb-4 transition-transform duration-200 ease-out motion-reduce:transition-none ${modo === "fija"
        ? "absolute inset-y-0 left-0 border-r border-line"
        // Asomada u oculta: tarjeta flotante que entra desde la izquierda.
        : `fixed top-0 bottom-2 left-2 z-40 overflow-hidden rounded-[14px] border border-line shadow-lg shadow-slate-300 ${modo === "asomada" ? "translate-x-0" : "-translate-x-[calc(100%+16px)]"}`}`}>
      {/* Zona para arrastrar la ventana; los semáforos de macOS se dibujan encima.
          Mide lo mismo que la TopBar (44 = 2 × 22, el centro de los semáforos). */}
      <div data-tauri-drag-region className="h-11 shrink-0" />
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
            <p>{locked}</p>
          </div>
        </div>
      )}
    </aside>
  );
}

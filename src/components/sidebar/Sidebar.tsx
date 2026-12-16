import { motion } from "motion/react";
import type { Unidad, VistaUnidad } from "../../api";
import { resorte } from "../ui/animacion";
import type { ViewId } from "../../types";
import { Badge } from "../ui/Badge";
import { Icon } from "../ui/Icon";
import { BotonMorph } from "../ui/Morph";
import { SidebarGroup } from "./SidebarGroup";
import { SidebarItem } from "./SidebarItem";
import { SidebarSearch } from "./SidebarSearch";
import { SidebarSectionLabel } from "./SidebarSectionLabel";
import { ArbolLecturas } from "./ArbolLecturas";

const ORIGEN_MAS = "origen-agregar-unidad";

const SOMBRA = "0 12px 32px rgba(15, 23, 42, 0.16)";

export function Sidebar({ modo, onEntrar, onSalir, unidades, unidadActiva, view, pendingReviews, locked, onNavigate, onOpenUnidad, onAgregarUnidad, origenModal, onOpenSettings, vistas, lecturaActiva, onLectura }: {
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
  onAgregarUnidad: (origen: string) => void;
  /** Botón del que salió el modal abierto, si hay uno (morph, TEC-09). */
  origenModal: string | null;
  onOpenSettings: () => void;
  /** Plan y lecturas de cada unidad con plan (HU-08). */
  vistas: Record<string, VistaUnidad>;
  /** Subtema cuya lectura está abierta en la unidad activa, o `null`. */
  lecturaActiva: string | null;
  onLectura: (unidad: string, subtema: string) => void;
}) {
  return (
    <motion.aside inert={modo === "oculta"} aria-hidden={modo === "oculta"}
      onMouseEnter={modo === "fija" ? undefined : onEntrar} onMouseLeave={modo === "fija" ? undefined : onSalir}
      // Fija: pegada al borde, en el lugar que le reserva App. Asomada u oculta: tarjeta
      // flotante encima del contenido; oculta, afuera de la pantalla a la izquierda.
      // La sombra es la misma en los dos modos (decisión del Estudiante): acompaña el
      // movimiento sin aparecer ni desaparecer de golpe.
      initial={false}
      animate={modo === "fija"
        ? { x: 0, left: 0, top: 0, bottom: 0, borderRadius: 0, boxShadow: SOMBRA }
        : { x: modo === "asomada" ? 0 : -(272 + 24), left: 8, top: 0, bottom: 8, borderRadius: 14, boxShadow: SOMBRA }}
      transition={resorte}
      className={`fixed z-40 flex w-[272px] flex-col gap-1 overflow-hidden bg-sidebar px-4 pb-4 ${modo === "fija" ? "border-r border-line" : "border border-line"}`}>
      {/* Zona para arrastrar la ventana; los semáforos de macOS se dibujan encima.
          Mide lo mismo que la TopBar (44 = 2 × 22, el centro de los semáforos). */}
      <div data-tauri-drag-region className="h-11 shrink-0" />
      <SidebarSearch />
      <SidebarItem label="Hoy" icon="check" active={false} onClick={() => onNavigate("summary")}
        trailing={pendingReviews > 0 && <Badge variant="count" label={`${pendingReviews} repasos pendientes`}>{pendingReviews}</Badge>} />
      <SidebarItem label="Calendario" icon="calendar" active={view === "calendar"} onClick={() => onNavigate("calendar")} />

      <SidebarSectionLabel action={
        <BotonMorph id={ORIGEN_MAS} abierto={origenModal === ORIGEN_MAS} radio={6} onClick={() => onAgregarUnidad(ORIGEN_MAS)}
          aria-label="Agregar unidad de estudio" title="Agregar unidad de estudio"
          className="flex size-6 items-center justify-center text-ink-muted hover:bg-white/60 hover:text-ink">
          <Icon name="plus" size={15} strokeWidth={2} />
        </BotonMorph>
      }>Unidades de estudio</SidebarSectionLabel>
      <div className="flex min-h-0 flex-col gap-1 overflow-y-auto">
        {unidades.length === 0 && <p className="px-2.5 text-[13px] text-ink-faint">Todavía no agregaste ninguna.</p>}
        {unidades.map((u) => (
          // El nombre abre el panel de la unidad; debajo, sus lecturas generadas.
          <SidebarGroup key={u.id} label={u.nombre} defaultOpen={u.id === unidadActiva}
            activo={view === "summary" && unidadActiva === u.id} onAbrir={() => onOpenUnidad(u.id)}>
            {vistas[u.id] && (
              <ArbolLecturas vista={vistas[u.id]} lecturaActiva={view === "reading" && unidadActiva === u.id ? lecturaActiva : null}
                onLectura={(s) => onLectura(u.id, s)} />
            )}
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
    </motion.aside>
  );
}

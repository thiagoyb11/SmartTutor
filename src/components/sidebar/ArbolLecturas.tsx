import type { VistaUnidad } from "../../api";
import { EstadoIcono } from "../lecturas/EstadoIcono";
import { SidebarItem } from "./SidebarItem";

/** Lecturas generadas de una unidad (HU-08). Los temas son rótulos, no carpetas: todas
 *  las lecturas van al mismo nivel, así el Sidebar no necesita scroll horizontal.
 *  Los subtemas sin lectura y los temas sin ninguna no aparecen (se ven en el Plan). */
export function ArbolLecturas({ vista, lecturaActiva, onLectura }: {
  vista: VistaUnidad;
  lecturaActiva: string | null;
  onLectura: (subtema: string) => void;
}) {
  const disponibles = new Set(vista.lecturas);
  return (
    <>
      {vista.plan.temas.map((t) => {
        const generadas = t.subtemas.filter((s) => disponibles.has(s.id));
        if (generadas.length === 0) return null;
        return (
          <div key={t.id} className="flex flex-col gap-0.5">
            <div className="truncate px-2.5 pt-2.5 pb-0.5 text-[11.5px] font-medium tracking-wide text-ink-faint uppercase" title={`${t.id}. ${t.titulo}`}>
              {t.id} · {t.titulo}
            </div>
            {generadas.map((s) => (
              <SidebarItem key={s.id} nested label={`${s.id} ${s.titulo}`} title={`${s.id} ${s.titulo}`}
                leading={<EstadoIcono estado={s.estado} />}
                active={lecturaActiva === s.id} onClick={() => onLectura(s.id)} />
            ))}
          </div>
        );
      })}
    </>
  );
}

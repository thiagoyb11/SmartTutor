import { useEffect, useRef, useState } from "react";
import type { Unidad } from "../../api";
import type { CalendarEntry } from "../../types";
import { CalendarView } from "../views/CalendarView";

const nombresMes = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];

/** Calendario con las fechas de examen de las unidades (HU-06). Los repasos llegan con el motor (TEC-04). */
export function CalendarioUnidades({ unidades }: { unidades: Unidad[] }) {
  const hoy = new Date();
  const [mes, setMes] = useState({ anio: hoy.getFullYear(), mes: hoy.getMonth() });
  const [direccion, setDireccion] = useState<1 | -1>(1);
  const contenedor = useRef<HTMLDivElement>(null);
  const primero = new Date(mes.anio, mes.mes, 1);
  const prefijo = `${mes.anio}-${String(mes.mes + 1).padStart(2, "0")}-`;
  // Varias unidades pueden rendir el mismo día.
  const porDia = new Map<number, string[]>();
  for (const u of unidades) {
    if (!u.fecha_examen?.startsWith(prefijo)) continue;
    const dia = Number(u.fecha_examen.slice(8));
    porDia.set(dia, [...(porDia.get(dia) ?? []), u.nombre]);
  }
  const entries: CalendarEntry[] = [...porDia].map(([day, nombres]) => ({ day, exam: nombres.join(" · ") }));
  const esEsteMes = mes.anio === hoy.getFullYear() && mes.mes === hoy.getMonth();
  const mover = (d: 1 | -1) => {
    setDireccion(d);
    setMes((m) => {
      const f = new Date(m.anio, m.mes + d, 1);
      return { anio: f.getFullYear(), mes: f.getMonth() };
    });
  };
  const moverRef = useRef(mover);
  moverRef.current = mover;

  // Deslizar con dos dedos hacia los costados cambia de mes, como pasar de escritorio en Mac:
  // un cambio por gesto, que termina cuando dejan de llegar eventos de la rueda.
  useEffect(() => {
    const el = contenedor.current;
    if (!el) return;
    let acumulado = 0;
    let usado = false;
    let fin: number | undefined;
    const rueda = (e: WheelEvent) => {
      if (Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return;
      e.preventDefault();
      window.clearTimeout(fin);
      fin = window.setTimeout(() => { acumulado = 0; usado = false; }, 180);
      if (usado) return;
      acumulado += e.deltaX;
      if (Math.abs(acumulado) > 60) {
        usado = true;
        moverRef.current(acumulado > 0 ? 1 : -1);
      }
    };
    el.addEventListener("wheel", rueda, { passive: false });
    return () => { el.removeEventListener("wheel", rueda); window.clearTimeout(fin); };
  }, []);
  const boton = "flex size-8 items-center justify-center rounded-[8px] text-ink-muted hover:bg-control";

  return (
    <div ref={contenedor}>
    <CalendarView direccion={direccion}
        nav={<span className="flex gap-1">
          <button className={boton} aria-label="Mes anterior" onClick={() => mover(-1)}>‹</button>
          <button className={boton} aria-label="Mes siguiente" onClick={() => mover(1)}>›</button>
        </span>} title={`${nombresMes[mes.mes]} ${mes.anio}`}
        firstWeekday={(primero.getDay() + 6) % 7}
        days={new Date(mes.anio, mes.mes + 1, 0).getDate()}
        today={esEsteMes ? hoy.getDate() : 0}
        entries={entries} />
    </div>
  );
}

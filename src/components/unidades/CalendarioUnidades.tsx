import { useState } from "react";
import type { Unidad } from "../../api";
import type { CalendarEntry } from "../../types";
import { CalendarView } from "../views/CalendarView";

const nombresMes = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];

/** Calendario con las fechas de examen de las unidades (HU-06). Los repasos llegan con el motor (TEC-04). */
export function CalendarioUnidades({ unidades }: { unidades: Unidad[] }) {
  const hoy = new Date();
  const [mes, setMes] = useState({ anio: hoy.getFullYear(), mes: hoy.getMonth() });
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
  const mover = (d: number) => {
    const f = new Date(mes.anio, mes.mes + d, 1);
    setMes({ anio: f.getFullYear(), mes: f.getMonth() });
  };
  const boton = "flex size-8 items-center justify-center rounded-[8px] text-ink-muted hover:bg-control";

  return (
    <CalendarView
        nav={<span className="flex gap-1">
          <button className={boton} aria-label="Mes anterior" onClick={() => mover(-1)}>‹</button>
          <button className={boton} aria-label="Mes siguiente" onClick={() => mover(1)}>›</button>
        </span>} title={`${nombresMes[mes.mes]} ${mes.anio}`}
        firstWeekday={(primero.getDay() + 6) % 7}
        days={new Date(mes.anio, mes.mes + 1, 0).getDate()}
        today={esEsteMes ? hoy.getDate() : 0}
        entries={entries} />
  );
}

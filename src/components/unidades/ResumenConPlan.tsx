import { useEffect, useState } from "react";
import { leerPlan, type Plan, type Unidad } from "../../api";
import type { StatCardData, StudyDay } from "../../types";
import { SummaryView } from "../views/SummaryView";
import { duracion, fechaCorta, diasHasta } from "./formato";

const marcas = { Pendiente: "○", EnCurso: "◐", Aprobado: "●", ConDeuda: "◑" } as const;

/** Resumen de una unidad con plan: estadísticas (en cero hasta que se estudie) y el plan. */
export function ResumenConPlan({ unidad }: { unidad: Unidad }) {
  const [plan, setPlan] = useState<Plan | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setPlan(null);
    leerPlan(unidad.id).then((r) => {
      if (r.status === "ok") setPlan(r.data);
      else setError(r.error.tipo === "PlanInvalido" ? r.error.detalle.mensaje : r.error.tipo);
    });
  }, [unidad.id]);

  const dias = unidad.fecha_examen ? diasHasta(unidad.fecha_examen) : null;
  const stats: StatCardData[] = [
    { label: "Progreso", value: "0%", caption: "Todavía no empezaste" },
    { label: "Tiempo restante", value: plan ? `~${duracion(plan.total_min)}` : "—", caption: "Estimación inicial" },
    { label: "Repasos vencidos", value: "0", caption: "Sin repasos todavía" },
    {
      label: "Examen",
      value: unidad.fecha_examen ? fechaCorta(unidad.fecha_examen) : "Sin fecha",
      caption: dias == null ? "Cargala al rehacer el plan" : dias === 0 ? "es hoy" : `en ${dias} días`,
    },
  ];

  return (
    <SummaryView stats={stats} days={ultimosDias(14)}>
      <div className="-mx-9 my-8 h-px bg-line" />
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-[22px] font-bold">Plan de estudio</h2>
        {plan && <span className="text-[13px] text-ink-muted">{duracion(plan.lectura_min)} de lectura · ~{duracion(plan.total_min)} en total</span>}
      </div>
      {error && <p role="alert" className="mt-4 text-[13.5px] text-alert">No se pudo leer el plan: {error}</p>}
      {plan && (
        <div className="mt-4 flex flex-col gap-3">
          {plan.temas.map((t) => (
            <div key={t.id} className="rounded-card bg-surface px-5 py-4 shadow-card">
              <div className="flex items-baseline justify-between gap-3">
                <h3 className="text-[15px] font-semibold">{t.id}. {t.titulo}</h3>
                <span className="shrink-0 text-[13px] text-ink-muted">{duracion(t.subtemas.reduce((a, s) => a + s.minutos, 0))}</span>
              </div>
              <ul className="mt-2 flex flex-col gap-1">
                {t.subtemas.map((s) => (
                  <li key={s.id} className="flex items-baseline gap-2.5 text-[13.5px]" title={s.puntos_clave.join(" · ")}>
                    <span aria-hidden="true" className="text-ink-faint">{marcas[s.estado]}</span>
                    <span className="w-8 shrink-0 text-ink-faint tabular-nums">{s.id}</span>
                    <span className="flex-1">{s.titulo}</span>
                    <span className="shrink-0 text-ink-muted tabular-nums">~{s.minutos} min</span>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      )}
    </SummaryView>
  );
}

/** Últimos días sin estudio, para que el gráfico tenga su eje. */
function ultimosDias(n: number): StudyDay[] {
  const hoy = new Date();
  return Array.from({ length: n }, (_, i) => {
    const d = new Date(hoy);
    d.setDate(hoy.getDate() - (n - 1 - i));
    return { label: String(d.getDate()), readingMin: 0, quizMin: 0, reviewMin: 0 };
  });
}

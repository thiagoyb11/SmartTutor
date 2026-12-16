import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import type { FilaLog, Unidad, VistaUnidad } from "../../api";
import { transicion } from "../ui/animacion";
import { EstadoIcono } from "../lecturas/EstadoIcono";
import { diasHasta, duracion, fechaCorta } from "./formato";

type Pestana = "inicio" | "plan" | "historial";
const pestanas: { id: Pestana; label: string }[] = [
  { id: "inicio", label: "Inicio" },
  { id: "plan", label: "Plan" },
  { id: "historial", label: "Historial" },
];

/** Panel de una unidad con plan (HU-08): pestañas Inicio, Plan e Historial. */
export function PanelUnidad({ unidad, vista, onLectura }: { unidad: Unidad; vista: VistaUnidad; onLectura: (subtema: string) => void }) {
  const [pestana, setPestana] = useState<Pestana>("inicio");
  const subtemas = vista.plan.temas.flatMap((t) => t.subtemas);
  const dias = unidad.fecha_examen ? diasHasta(unidad.fecha_examen) : null;

  return (
    <div className="mx-auto max-w-[880px]">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-[26px] font-bold">{unidad.nombre}</h1>
          <p className="mt-1 text-[13px] text-ink-muted">
            {unidad.fecha_examen ? `Examen el ${fechaCorta(unidad.fecha_examen)}${dias != null && dias >= 0 ? (dias === 0 ? " (hoy)" : ` (en ${dias} días)`) : ""}` : "Sin fecha de examen"}
            {" · "}{vista.plan.temas.length} temas · {subtemas.length} subtemas
          </p>
        </div>
        <div role="tablist" aria-label="Vistas de la unidad" className="flex gap-1 rounded-[11px] bg-control p-1">
          {pestanas.map((p) => (
            <button key={p.id} role="tab" aria-selected={pestana === p.id} onClick={() => setPestana(p.id)}
              className={`relative rounded-[8px] px-3.5 py-1.5 text-[13.5px] ${pestana === p.id ? "font-medium text-ink" : "text-ink-muted hover:text-ink"}`}>
              {pestana === p.id && <motion.span layoutId={`pestana-${unidad.id}`} className="absolute inset-0 rounded-[8px] bg-surface shadow-pill" transition={transicion} />}
              <span className="relative">{p.label}</span>
            </button>
          ))}
        </div>
      </div>

      <AnimatePresence mode="wait" initial={false}>
        <motion.div key={pestana} className="mt-7" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={transicion}>
          {pestana === "inicio" && <Inicio vista={vista} onLectura={onLectura} />}
          {pestana === "plan" && <Plan vista={vista} onLectura={onLectura} />}
          {pestana === "historial" && <Historial filas={vista.log} />}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

/** 1.82 → "1,82" (números del motor, con coma como en plan.md). */
const decimal = (x: number | null) => (x == null ? "—" : x.toFixed(2).replace(".", ","));

const cerrado = (estado: string) => estado === "Aprobado" || estado === "ConDeuda";

function Inicio({ vista, onLectura }: { vista: VistaUnidad; onLectura: (subtema: string) => void }) {
  const { plan, reviews } = vista;
  const subtemas = plan.temas.flatMap((t) => t.subtemas);
  const hechos = subtemas.filter((s) => cerrado(s.estado)).length;
  const pct = subtemas.length ? Math.round((hechos / subtemas.length) * 100) : 0;
  const siguiente = subtemas.find((s) => s.estado === "EnCurso") ?? subtemas.find((s) => s.estado === "Pendiente");
  const hoy = new Date().toLocaleDateString("sv-SE"); // AAAA-MM-DD local
  const vencidos = reviews.cola.filter((r) => r.proximo <= hoy);
  const falsaSeguridad = vencidos.filter((r) => r.prioridad === "FalsaSeguridad").length;
  const factor = plan.encabezado.factor;
  const disponibles = new Set(vista.lecturas);

  return (
    <div className="flex flex-col gap-5">
      <div className="rounded-card bg-surface px-6 py-5 shadow-card">
        <div className="flex items-baseline justify-between gap-4">
          <span className="text-sm text-ink-muted">Avance</span>
          <span className="text-right text-[13px] text-ink-muted">{hechos} de {subtemas.length} subtemas · ~{duracion(plan.total_min)} estimados en total</span>
        </div>
        <div className="mt-2 text-[40px] leading-none font-bold tracking-tight">{pct}%</div>
        <div className="mt-4 h-2.5 overflow-hidden rounded-full bg-track">
          <motion.div className="h-full rounded-full bg-gradient-to-r from-[#2563EB] to-[#1D4ED8]"
            initial={{ width: 0 }} animate={{ width: `${pct}%` }} transition={{ type: "spring", bounce: 0, duration: 0.8 }} />
        </div>
      </div>

      <div className="grid grid-cols-[repeat(auto-fit,minmax(190px,1fr))] gap-4">
        <Tarjeta titulo="Siguiente paso" valor={siguiente ? `${siguiente.id} ${siguiente.titulo}` : "Todo cerrado"}
          pie={siguiente ? `~${siguiente.minutos} min de lectura` : "Falta el examen final"}
          accion={siguiente && disponibles.has(siguiente.id) && (
            <button onClick={() => onLectura(siguiente.id)} className="mt-3 h-9 rounded-[10px] bg-ink px-3.5 text-[13.5px] font-semibold text-white hover:bg-ink-soft">Abrir lectura</button>
          )} />
        <Tarjeta titulo="Repasos vencidos hoy" valor={String(vencidos.length)} alerta={vencidos.length > 0}
          pie={vencidos.length === 0 ? "Al día" : falsaSeguridad > 0 ? `${falsaSeguridad} con falsa seguridad` : "Ninguno con falsa seguridad"} />
        <Tarjeta titulo="Factor de ritmo" valor={factor ? decimal(factor.actual) : "—"}
          pie={factor ? `${factor.mediciones} ${factor.mediciones === 1 ? "medición" : "mediciones"} · inicial ${decimal(factor.inicial)}` : "Se mide al cerrar el primer subtema"} />
      </div>

      <div className="rounded-card bg-surface px-6 py-5 shadow-card">
        <h2 className="text-[15px] font-semibold">Por tema</h2>
        <ul className="mt-3 flex flex-col gap-3">
          {plan.temas.map((t) => {
            const h = t.subtemas.filter((s) => cerrado(s.estado)).length;
            const p = Math.round((h / t.subtemas.length) * 100);
            return (
              <li key={t.id} className="grid grid-cols-[minmax(0,1fr)_140px_150px] items-center gap-4 text-[13.5px]">
                <span className="truncate" title={t.titulo}><span className="text-ink-faint">{t.id}</span> {t.titulo}</span>
                <span className="h-1.5 overflow-hidden rounded-full bg-track">
                  <motion.span className={`block h-full rounded-full ${p === 100 ? "bg-emerald-500" : "bg-blue-500"}`}
                    initial={{ width: 0 }} animate={{ width: `${p}%` }} transition={{ type: "spring", bounce: 0, duration: 0.8 }} />
                </span>
                <span className="text-right text-ink-muted tabular-nums">
                  {h}/{t.subtemas.length}{t.quiz_intermedio ? ` · quiz ${t.quiz_intermedio.resultado}` : ""}
                </span>
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}

function Tarjeta({ titulo, valor, pie, alerta = false, accion }: { titulo: string; valor: string; pie: string; alerta?: boolean; accion?: ReactNode }) {
  return (
    <div className="flex flex-col rounded-card bg-surface px-5 py-[18px] shadow-card">
      <span className="text-sm text-ink-muted">{titulo}</span>
      <span className={`mt-2.5 text-[22px] leading-tight font-bold tracking-tight ${alerta ? "text-alert" : ""}`}>{valor}</span>
      <span className="mt-1.5 text-[13px] text-ink-accent">{pie}</span>
      {accion && <div className="mt-auto">{accion}</div>}
    </div>
  );
}

function Plan({ vista, onLectura }: { vista: VistaUnidad; onLectura: (subtema: string) => void }) {
  const disponibles = new Set(vista.lecturas);
  const examen = vista.plan.examen_final;
  return (
    <div className="flex flex-col gap-3">
      {vista.plan.temas.map((t) => (
        <div key={t.id} className="rounded-card bg-surface px-5 py-4 shadow-card">
          <div className="flex items-baseline justify-between gap-3">
            <h3 className="text-[15px] font-semibold"><span className="text-ink-faint">{t.id}</span> {t.titulo}</h3>
            <span className="shrink-0 text-[12.5px] text-ink-muted">
              {t.quiz_intermedio ? `Quiz intermedio ${t.quiz_intermedio.resultado}` : "Quiz intermedio pendiente"}
            </span>
          </div>
          <ul className="mt-2.5 flex flex-col">
            {t.subtemas.map((s) => (
              <li key={s.id}>
                <button disabled={!disponibles.has(s.id)} onClick={() => onLectura(s.id)} title={s.puntos_clave.join(" · ")}
                  className="flex w-full items-center gap-3 rounded-[9px] px-2 py-1.5 text-left text-[13.5px] enabled:hover:bg-control disabled:cursor-default">
                  <EstadoIcono estado={s.estado} />
                  <span className="w-7 shrink-0 text-ink-faint tabular-nums">{s.id}</span>
                  <span className={`flex-1 truncate ${s.estado === "Pendiente" ? "text-ink-muted" : ""}`}>{s.titulo}</span>
                  <span className="shrink-0 text-[12.5px] text-ink-muted tabular-nums">
                    {s.resultado?.quiz ? `quiz ${s.resultado.quiz.split(" ")[0]}` : s.estado === "EnCurso" ? "en curso" : `~${s.minutos} min`}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <div className="flex items-center justify-between rounded-card border border-dashed border-line px-5 py-4 text-[14px]">
        <span className="font-semibold">Examen final</span>
        <span className="text-ink-muted">{examen ? `${fechaCorta(examen.fecha)} · ${examen.resultado}` : "Pendiente · se habilita al cerrar todos los temas"}</span>
      </div>
    </div>
  );
}

const colorActividad: Record<string, string> = {
  pretest: "bg-control text-ink-muted",
  subtema: "bg-blue-50 text-blue-700",
  revancha: "bg-amber-50 text-amber-700",
  "quiz intermedio": "bg-emerald-50 text-emerald-700",
  "examen final": "bg-ink text-white",
  repaso: "bg-review-bg text-review-ink",
};

function Historial({ filas }: { filas: FilaLog[] }) {
  if (filas.length === 0) {
    return <p className="rounded-card bg-surface px-6 py-8 text-center text-[14px] text-ink-muted shadow-card">Todavía no hay actividad. Lo que estudies va a aparecer acá.</p>;
  }
  // log.md crece hacia abajo: lo más reciente primero.
  const recientes = [...filas].reverse();
  const dias = [...new Set(recientes.map((f) => f.fecha))];
  return (
    <div className="flex flex-col gap-6">
      {dias.map((d) => (
        <section key={d}>
          <h3 className="mb-2 text-[13px] font-medium text-ink-faint first-letter:uppercase">
            {new Date(d + "T12:00").toLocaleDateString("es-AR", { weekday: "long", day: "numeric", month: "long" })}
          </h3>
          <ul className="overflow-hidden rounded-card bg-surface shadow-card">
            {recientes.filter((f) => f.fecha === d).map((f, i) => (
              <li key={i} className="grid grid-cols-[130px_minmax(0,1fr)_auto_auto] items-center gap-4 border-t border-line px-5 py-2.5 text-[13.5px] first:border-t-0">
                <span className={`w-fit rounded-full px-2.5 py-0.5 text-[12px] font-medium ${colorActividad[f.actividad] ?? "bg-control text-ink-muted"}`}>{f.actividad}</span>
                <span className="truncate" title={f.alcance}>{f.alcance}</span>
                <span className="font-medium tabular-nums">{f.resultado}</span>
                <span className="w-[130px] truncate text-right text-[12.5px] text-ink-muted" title={f.tiempo}>{f.tiempo}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}

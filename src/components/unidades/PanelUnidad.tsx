import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import type { Factor, Subtema, Unidad, VistaUnidad } from "../../api";
import { transicion } from "../ui/animacion";
import { Icon } from "../ui/Icon";
import { StatCard } from "../ui/StatCard";
import { StudyTimeChart } from "../views/StudyTimeChart";
import { EstadoIcono } from "../lecturas/EstadoIcono";
import { diasHasta, duracionCorta, fechaCorta } from "./formato";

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
    <div className="@container mx-auto max-w-[880px]">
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
          {pestana === "inicio" && <Inicio unidad={unidad} vista={vista} onLectura={onLectura} />}
          {pestana === "plan" && <Plan vista={vista} onLectura={onLectura} />}
          {pestana === "historial" && <Historial vista={vista} />}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

/** 1.82 → "1,82" (números del motor, con coma como en plan.md). */
const decimal = (x: number | null) => (x == null ? "—" : x.toFixed(2).replace(".", ","));

const cerrado = (estado: string) => estado === "Aprobado" || estado === "ConDeuda";

function Inicio({ unidad, vista, onLectura }: { unidad: Unidad; vista: VistaUnidad; onLectura: (subtema: string) => void }) {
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
  // Lo que falta, ajustado al ritmo del estudiante (sin mediciones, el estimado tal cual).
  const restante = Math.round(subtemas.filter((s) => !cerrado(s.estado)).reduce((t, s) => t + s.minutos, 0) * (factor?.actual ?? 1));
  const dias = unidad.fecha_examen ? diasHasta(unidad.fecha_examen) : null;

  return (
    <div className="flex flex-col gap-5">
      <div className="grid grid-cols-2 gap-4 @[780px]:grid-cols-4">
        <StatCard label="Progreso" value={`${pct}%`} caption={`${hechos} de ${subtemas.length} subtemas`} />
        <StatCard label="Tiempo restante" value={restante === 0 ? "—" : `~${duracionCorta(restante)}`}
          caption={factor?.actual != null ? `Con factor de ritmo ${decimal(factor.actual)}` : "Según lo estimado"} />
        <StatCard label="Repasos vencidos" value={String(vencidos.length)} tone={falsaSeguridad > 0 ? "alert" : "default"}
          caption={vencidos.length === 0 ? "Al día" : falsaSeguridad > 0 ? `${falsaSeguridad} con falsa seguridad` : "Ninguno con falsa seguridad"} />
        <StatCard label="Examen" value={unidad.fecha_examen ? fechaCorta(unidad.fecha_examen) : "Sin fecha"}
          caption={dias == null ? "No hay fecha cargada" : dias > 0 ? `en ${dias} ${dias === 1 ? "día" : "días"}` : dias === 0 ? "es hoy" : "ya pasó"} />
      </div>

      <div className="grid grid-cols-[repeat(auto-fit,minmax(260px,1fr))] gap-4">
        <Tarjeta titulo="Siguiente paso" valor={siguiente ? `${siguiente.id} ${siguiente.titulo}` : "Todo cerrado"}
          pie={siguiente ? `~${siguiente.minutos} min de lectura` : "Falta el examen final"}
          accion={siguiente && disponibles.has(siguiente.id) && (
            <button onClick={() => onLectura(siguiente.id)} className="mt-3 h-9 rounded-[10px] bg-ink px-3.5 text-[13.5px] font-semibold text-white hover:bg-ink-soft">Abrir lectura</button>
          )} />
        <TarjetaFactor factor={factor} ultimo={ultimaMedicion(subtemas)} />
      </div>

      <div className="rounded-card bg-surface px-6 py-5 shadow-card">
        <h2 className="text-[15px] font-semibold">Por tema</h2>
        <ul className="mt-3 flex flex-col gap-3.5">
          {plan.temas.map((t) => {
            const h = t.subtemas.filter((s) => cerrado(s.estado)).length;
            const nota = t.quiz_intermedio ? puntaje(t.quiz_intermedio.resultado) : null;
            return (
              <li key={t.id} className="flex items-center gap-3 text-[13.5px]">
                <Anillo avance={h / t.subtemas.length} />
                <div className="min-w-0 flex-1">
                  <div className="truncate" title={t.titulo}><span className="text-ink-faint">{t.id}</span> <span className="font-medium">{t.titulo}</span></div>
                  <div className="text-[12px] text-ink-faint">{h} de {t.subtemas.length} {t.subtemas.length === 1 ? "subtema" : "subtemas"}</div>
                </div>
                {nota == null
                  ? <span className="text-[13px] text-ink-faint">Sin quiz</span>
                  : <span className={`flex items-center gap-1.5 text-[14px] font-semibold tabular-nums ${nota >= APROBADO ? "text-ok" : "text-alert"}`}>
                      <Marca aprobado={nota >= APROBADO} />{nota}/100
                    </span>}
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}

/** Desde este puntaje (sobre 100) un quiz se pinta en verde. */
const APROBADO = 60;

/** "10/12 (83%)" → 83. Sin porcentaje, lo calcula de la fracción. */
function puntaje(resultado: string): number | null {
  const pct = resultado.match(/\((\d+)\s*%\)/);
  if (pct) return Number(pct[1]);
  const frac = resultado.match(/(\d+)\s*\/\s*(\d+)/);
  return frac && Number(frac[2]) > 0 ? Math.round((Number(frac[1]) / Number(frac[2])) * 100) : null;
}

/** Anillo que se llena con los subtemas cerrados del tema: verde si está completo. */
function Anillo({ avance }: { avance: number }) {
  return (
    <svg width="28" height="28" viewBox="0 0 28 28" className="shrink-0 -rotate-90" aria-hidden>
      <circle cx="14" cy="14" r="12" fill="none" strokeWidth="3.5" className="stroke-track" />
      {avance > 0 && (
        <motion.circle cx="14" cy="14" r="12" fill="none" strokeWidth="3.5" strokeLinecap="round"
          className={avance === 1 ? "stroke-emerald-500" : "stroke-blue-500"}
          initial={{ pathLength: 0 }} animate={{ pathLength: avance }} transition={{ type: "spring", bounce: 0, duration: 0.8 }} />
      )}
    </svg>
  );
}

/** ✓ verde o ✗ roja en un círculo, junto al puntaje. */
function Marca({ aprobado }: { aprobado: boolean }) {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" aria-label={aprobado ? "Aprobado" : "Desaprobado"}>
      <circle cx="8" cy="8" r="8" fill="currentColor" />
      <path d={aprobado ? "M4.8 8.2l2.1 2.1 4.3-4.4" : "M5.5 5.5l5 5M10.5 5.5l-5 5"} stroke="#fff" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" fill="none" />
    </svg>
  );
}

/** El último subtema cerrado con el tiempo medido (por fecha; a igual fecha, el último del plan). */
function ultimaMedicion(subtemas: Subtema[]) {
  let ultimo: { subtema: Subtema; minutos: number; estimado: number; r: number | null } | null = null;
  for (const s of subtemas) {
    const t = s.resultado?.tiempo;
    if (t && s.resultado && (!ultimo || s.resultado.fecha >= ultimo.subtema.resultado!.fecha)) ultimo = { subtema: s, ...t };
  }
  return ultimo;
}

/**
 * Factor de ritmo, con una flecha que dice si subió o bajó con la última lección y un tip
 * con su tiempo. El factor se corre siempre hacia el ritmo de la última lección, así que
 * comparar ese ritmo con el factor actual da la dirección sin conocer la fórmula del motor.
 * Subir es malo (tardás más que lo estimado): ▲ rojo, ▼ verde.
 */
function TarjetaFactor({ factor, ultimo }: { factor: Factor | null | undefined; ultimo: ReturnType<typeof ultimaMedicion> }) {
  const actual = factor?.actual ?? null;
  const sube = factor && actual != null && factor.mediciones > 1 && ultimo?.r != null && ultimo.r !== actual ? ultimo.r > actual : null;
  const diferencia = ultimo ? ultimo.minutos - ultimo.estimado : 0;
  return (
    <div className="flex flex-col rounded-card bg-surface px-5 py-[18px] shadow-card">
      <span className="text-sm text-ink-muted">Factor de ritmo</span>
      <div className="mt-2.5 flex items-center justify-between gap-3">
        <span className="text-[22px] leading-tight font-bold tracking-tight">{decimal(actual)}</span>
        {sube != null && (
          <span aria-label={sube ? "Subió con la última lección" : "Bajó con la última lección"}
            className={`flex h-6 items-center rounded-full px-2 ${sube ? "bg-alert-bg text-alert" : "bg-ok-bg text-ok"}`}>
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden><path d={sube ? "M5 1.5L9 8H1z" : "M5 8.5L1 2h8z"} fill="currentColor" /></svg>
          </span>
        )}
      </div>
      <span className="mt-1.5 text-[13px] text-ink-accent">
        {factor ? `${factor.mediciones} ${factor.mediciones === 1 ? "medición" : "mediciones"} · inicial ${decimal(factor.inicial)}` : "Se mide al cerrar el primer subtema"}
      </span>
      {ultimo && (
        <p className="mt-3.5 flex gap-2 rounded-[10px] bg-control/70 px-2.5 py-2 text-[12.5px] leading-[18px] text-ink-muted">
          <span className="mt-0.5 shrink-0"><Icon name="idea" size={14} strokeWidth={2} /></span>
          <span>
            En <span className="font-medium text-ink">{ultimo.subtema.id} {ultimo.subtema.titulo}</span> tardaste {ultimo.minutos} min
            {diferencia === 0 ? ", justo lo esperado." : `, ${Math.abs(diferencia)} ${diferencia > 0 ? "más" : "menos"} que los ${ultimo.estimado} esperados.`}
          </span>
        </p>
      )}
    </div>
  );
}

function Tarjeta({ titulo, valor, pie, accion }: { titulo: string; valor: string; pie: string; accion?: ReactNode }) {
  return (
    <div className="flex flex-col rounded-card bg-surface px-5 py-[18px] shadow-card">
      <span className="text-sm text-ink-muted">{titulo}</span>
      <span className="mt-2.5 text-[22px] leading-tight font-bold tracking-tight">{valor}</span>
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

/** Minutos de lectura medidos, uno por subtema cerrado (los de quizzes y repasos llegan con HU-36). */
function sesiones(vista: VistaUnidad) {
  return vista.plan.temas.flatMap((t) => t.subtemas).flatMap((s) =>
    s.resultado?.tiempo ? [{ fecha: s.resultado.fecha, lectura: s.resultado.tiempo.minutos, quiz: 0, repaso: 0 }] : []);
}

function Historial({ vista }: { vista: VistaUnidad }) {
  const filas = vista.log;
  const grafico = <StudyTimeChart sesiones={sesiones(vista)} />;
  if (filas.length === 0) {
    return (
      <div className="flex flex-col gap-6">
        {grafico}
        <p className="rounded-card bg-surface px-6 py-8 text-center text-[14px] text-ink-muted shadow-card">Todavía no hay actividad. Lo que estudies va a aparecer acá.</p>
      </div>
    );
  }
  // log.md crece hacia abajo: lo más reciente primero.
  const recientes = [...filas].reverse();
  const dias = [...new Set(recientes.map((f) => f.fecha))];
  return (
    <div className="flex flex-col gap-6">
      {grafico}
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

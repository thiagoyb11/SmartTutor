import { useEffect, useRef, useState } from "react";
import {
  cancelarInicializacion, escucharInicializacion, inicializarPlan, responderInicializacion,
  type PreguntaInicio, type RespuestaInicio, type Unidad,
} from "../../api";
import { LogoAnimado } from "../agente/LogoAnimado";
import { PreguntaInicioCard } from "./PreguntaInicioCard";

type Fase =
  | { tipo: "trabajando" }
  | { tipo: "preguntas"; preguntas: PreguntaInicio[] }
  | { tipo: "fallo"; motivo: string };

/**
 * Página de inicialización (CU-02 p.3): ocupa la vista central, sin panel
 * Tutor, con la traza de razonamiento del agente y sus preguntas.
 */
export function InicializacionView({ unidad, onListo, onCancelada }: {
  unidad: Unidad;
  onListo: (unidad: Unidad) => void;
  onCancelada: () => void;
}) {
  const [fase, setFase] = useState<Fase>({ tipo: "trabajando" });
  const [traza, setTraza] = useState("");
  const [intento, setIntento] = useState(0);
  const finTraza = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let dejar: (() => void) | undefined;
    let activo = true;
    setFase({ tipo: "trabajando" });
    setTraza("");
    escucharInicializacion(unidad.id, (paso) => {
      if (paso.tipo === "Razonamiento") setTraza((t) => t + paso.datos);
      else if (paso.tipo === "Preguntas") setFase({ tipo: "preguntas", preguntas: paso.datos });
      else if (paso.tipo === "Fallo") setFase({ tipo: "fallo", motivo: paso.datos });
      else if (paso.tipo === "Listo") onListo(paso.datos);
    }).then(async (f) => {
      if (!activo) return f();
      dejar = f;
      // Se escucha antes de lanzar, para no perder los primeros pasos.
      const r = await inicializarPlan(unidad.id);
      if (r.status === "error") setFase({ tipo: "fallo", motivo: r.error.tipo === "NoEncontrado" ? "No hay un agente conectado." : r.error.tipo });
    });
    return () => { activo = false; dejar?.(); };
  }, [unidad.id, intento]);

  useEffect(() => { finTraza.current?.scrollIntoView({ block: "end" }); }, [traza]);

  async function cancelar() {
    await cancelarInicializacion(unidad.id);
    onCancelada();
  }

  async function responder(respuestas: RespuestaInicio[]) {
    setFase({ tipo: "trabajando" });
    const r = await responderInicializacion(unidad.id, respuestas);
    if (r.status === "error") setFase({ tipo: "fallo", motivo: r.error.tipo });
  }

  return (
    <div className="mx-auto flex h-full max-w-[680px] flex-col gap-5">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-[26px] font-bold">Armando el plan de estudio</h1>
          <p className="mt-1 text-[13.5px] text-ink-muted">{unidad.nombre}</p>
        </div>
        {fase.tipo !== "fallo" && (
          <button onClick={cancelar}
            className="h-9 shrink-0 rounded-[8px] border border-line bg-surface px-4 text-[14px] font-medium text-ink-soft hover:bg-control">
            Cancelar
          </button>
        )}
      </div>

      {fase.tipo === "fallo" ? (
        <div role="alert" className="flex flex-col items-start gap-3 rounded-card bg-surface p-6 shadow-card">
          <p className="text-[15px] font-semibold">No se pudo generar el plan</p>
          <p className="text-[13.5px] text-ink-muted">{fase.motivo}</p>
          <div className="flex gap-2">
            <button onClick={() => setIntento((n) => n + 1)}
              className="h-9 rounded-[8px] bg-[#2563EB] px-4 text-[14px] font-semibold text-white hover:bg-[#1D4ED8]">Reintentar</button>
            <button onClick={onCancelada}
              className="h-9 rounded-[8px] border border-line bg-surface px-4 text-[14px] font-medium text-ink-soft hover:bg-control">Volver</button>
          </div>
        </div>
      ) : fase.tipo === "preguntas" ? (
        <PreguntasInicio key={intento} preguntas={fase.preguntas} onContinuar={responder} />
      ) : (
        <div className="flex min-h-0 flex-1 flex-col gap-3 rounded-card bg-surface p-5 shadow-card">
          <div className="flex items-center gap-3">
            <LogoAnimado size={28} />
            <p className="text-[14px] font-medium" aria-live="polite">El agente está trabajando…</p>
          </div>
          {traza && (
            <div className="min-h-0 flex-1 overflow-y-auto rounded-[10px] bg-canvas px-4 py-3 text-[13px] leading-relaxed whitespace-pre-wrap text-ink-muted">
              {traza}
              <div ref={finTraza} />
            </div>
          )}
        </div>
      )}
    </div>
  );
}

/** Una pregunta por pantalla, como el cuestionario; "Continuar" en la última. */
function PreguntasInicio({ preguntas, onContinuar }: {
  preguntas: PreguntaInicio[];
  onContinuar: (respuestas: RespuestaInicio[]) => void;
}) {
  const [indice, setIndice] = useState(0);
  const [respuestas, setRespuestas] = useState<string[]>(() => preguntas.map(() => ""));
  const pregunta = preguntas[indice];
  const ultima = indice === preguntas.length - 1;
  const lista = respuestas[indice].trim() !== "";

  function siguiente() {
    if (!ultima) return setIndice(indice + 1);
    onContinuar(preguntas.map((p, i) => ({ pregunta: p.texto, respuesta: respuestas[i].trim() })));
  }

  return (
    <section>
      <div className="flex items-center justify-between text-[13px] text-ink-muted">
        <span>Antes de armar el plan</span>
        <span>Pregunta {indice + 1} de {preguntas.length}</span>
      </div>
      <div aria-hidden="true" className="mt-2.5 mb-6 grid gap-1.5" style={{ gridTemplateColumns: `repeat(${preguntas.length}, minmax(0, 1fr))` }}>
        {preguntas.map((_, i) => (
          <span key={i} className={`h-1 rounded ${i < indice ? "bg-chart-blue" : i === indice ? "bg-ink" : "bg-track"}`} />
        ))}
      </div>
      <div className="rounded-panel bg-surface p-6 shadow-card">
        <PreguntaInicioCard key={pregunta.id + indice} pregunta={pregunta} valor={respuestas[indice]}
          onCambio={(v) => setRespuestas((prev) => prev.map((r, i) => (i === indice ? v : r)))} />
        <div className="mt-[22px] flex justify-between">
          <button onClick={() => setIndice(indice - 1)} disabled={indice === 0}
            className="h-10 rounded-[10px] px-3 text-sm font-medium text-ink-muted hover:bg-control disabled:invisible">
            Anterior
          </button>
          <button disabled={!lista} onClick={siguiente}
            className="h-10 rounded-[10px] bg-ink px-[18px] text-sm font-semibold text-white disabled:cursor-not-allowed disabled:opacity-40">
            {ultima ? "Continuar" : "Siguiente"}
          </button>
        </div>
      </div>
    </section>
  );
}

import type { Unidad } from "../../api";

/** Resumen de una unidad de estudio que todavía no tiene plan (HU-05). */
export function ResumenSinPlan({ unidad }: { unidad: Unidad }) {
  return (
    <div className="mx-auto flex max-w-[620px] flex-col gap-5">
      <div>
        <h1 className="text-[26px] font-bold">{unidad.nombre}</h1>
        <p className="mt-1 text-[13px] text-ink-faint">
          ID <code className="rounded bg-control px-1.5 py-0.5 text-ink-soft">{unidad.id}</code> · carpeta ~/SmartTutor/{unidad.id}
        </p>
      </div>
      <div className="flex flex-col items-start gap-3 rounded-card bg-surface p-6 shadow-card">
        <p className="text-[15px] font-semibold">Todavía no hay un plan de estudio</p>
        <p className="text-[13.5px] text-ink-muted">
          El agente lee tu material, lo divide en temas y subtemas y arma el plan.
        </p>
        {/* La inicialización la lanza HU-06. */}
        <button disabled title="Disponible próximamente"
          className="h-9 rounded-[8px] bg-[#2563EB] px-4 text-[14px] font-semibold text-white disabled:opacity-50">
          Inicializar plan
        </button>
      </div>
    </div>
  );
}

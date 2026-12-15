import type { Unidad } from "../../api";
import { BotonMorph } from "../ui/Morph";

const ORIGEN = "origen-inicializar-plan";

/** Resumen de una unidad de estudio que todavía no tiene plan (HU-05). */
export function ResumenSinPlan({ unidad, onInicializar, origenModal }: {
  unidad: Unidad;
  /** Recibe el botón de origen por si hace falta abrir "Conectá un proveedor". */
  onInicializar: (origen: string) => void;
  origenModal: string | null;
}) {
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
        <BotonMorph id={ORIGEN} abierto={origenModal === ORIGEN} radio={8} onClick={() => onInicializar(ORIGEN)}
          className="h-9 bg-[#2563EB] px-4 text-[14px] font-semibold text-white hover:bg-[#1D4ED8]">
          Inicializar plan
        </BotonMorph>
      </div>
    </div>
  );
}

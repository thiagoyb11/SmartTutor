import { BotonMorph } from "../ui/Morph";

const ORIGEN = "origen-primera-unidad";

/** Inicio sin unidades de estudio todavía. */
export function SinUnidades({ onAgregar, origenModal }: { onAgregar: (origen: string) => void; origenModal: string | null }) {
  return (
    <div className="mx-auto mt-16 flex max-w-[420px] flex-col items-center gap-3 text-center">
      <h1 className="text-[22px] font-bold">Empezá con tu primera unidad de estudio</h1>
      <p className="text-[14px] text-ink-muted">
        Una unidad de estudio es lo que preparás para un examen: cargás tu material y el tutor arma el plan.
      </p>
      <BotonMorph id={ORIGEN} abierto={origenModal === ORIGEN} radio={8} onClick={() => onAgregar(ORIGEN)}
        className="mt-1 h-9 bg-[#2563EB] px-4 text-[14px] font-semibold text-white hover:bg-[#1D4ED8]">
        Agregar unidad de estudio
      </BotonMorph>
    </div>
  );
}

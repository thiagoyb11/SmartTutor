/** Inicio sin unidades de estudio todavía. */
export function SinUnidades({ onAgregar }: { onAgregar: () => void }) {
  return (
    <div className="mx-auto mt-16 flex max-w-[420px] flex-col items-center gap-3 text-center">
      <h1 className="text-[22px] font-bold">Empezá con tu primera unidad de estudio</h1>
      <p className="text-[14px] text-ink-muted">
        Una unidad de estudio es lo que preparás para un examen: cargás tu material y el tutor arma el plan.
      </p>
      <button onClick={onAgregar}
        className="mt-1 h-9 rounded-[8px] bg-[#2563EB] px-4 text-[14px] font-semibold text-white hover:bg-[#1D4ED8]">
        Agregar unidad de estudio
      </button>
    </div>
  );
}

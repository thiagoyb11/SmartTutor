const levels = ["Adiviné", "Dudaba", "Bastante seguro", "Totalmente seguro"];

/** Confianza de 1 a 4, como en quiz-protocol.md de study-skills. */
export function ConfidenceSelector({ value, onChange }: { value: number | null; onChange: (level: number) => void }) {
  return (
    <fieldset>
      <legend className="mb-2 text-sm text-ink-muted">¿Qué tan seguro estás?</legend>
      <div className="grid grid-cols-4 gap-2">
        {levels.map((label, i) => {
          const level = i + 1;
          const selected = value === level;
          return (
            <button key={level} type="button" aria-pressed={selected} onClick={() => onChange(level)}
              className={`min-h-11 rounded-[10px] px-2 py-1.5 text-[13px] ${selected
                ? "bg-surface font-semibold text-ink outline-[1.5px] outline-ink -outline-offset-[1.5px]"
                : "border border-line bg-canvas text-ink-muted"}`}>
              {level} · {label}
            </button>
          );
        })}
      </div>
    </fieldset>
  );
}

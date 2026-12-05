import type { QuizOption } from "../../types";

export function QuizQuestion({ prompt, options, selected, onSelect }: {
  prompt: string;
  options: QuizOption[];
  selected: string | null;
  onSelect: (key: string) => void;
}) {
  return (
    <div>
      <p className="mb-[18px] text-lg leading-snug font-semibold">{prompt}</p>
      <div role="radiogroup" aria-label="Opciones" className="flex flex-col gap-2.5">
        {options.map((o) => {
          const on = selected === o.key;
          return (
            <button key={o.key} role="radio" aria-checked={on} onClick={() => onSelect(o.key)}
              className={`flex w-full items-center gap-3 rounded-xl px-3.5 py-3 text-left text-[15px] text-ink ${on
                ? "bg-select outline-[1.5px] outline-chart-blue -outline-offset-[1.5px]"
                : "border border-line bg-surface hover:bg-canvas"}`}>
              <span className={`flex size-[26px] shrink-0 items-center justify-center rounded-lg text-[13px] font-semibold ${on ? "bg-chart-blue text-white" : "bg-control text-ink-muted"}`}>
                {o.key}
              </span>
              <span>{o.text}</span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

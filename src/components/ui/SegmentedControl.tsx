export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

export function SegmentedControl<T extends string>({ options, value, onChange, label }: {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  label: string;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="flex gap-1.5">
      {options.map((o) => {
        const selected = o.value === value;
        return (
          <button key={o.value} role="radio" aria-checked={selected} onClick={() => onChange(o.value)}
            className={`rounded-lg px-2.5 py-1.5 text-[13px] ${selected
              ? "bg-surface text-ink outline-[1.5px] outline-ink -outline-offset-[1.5px]"
              : "bg-control text-ink-muted hover:text-ink"}`}>
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

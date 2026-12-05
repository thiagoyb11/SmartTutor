export function Breadcrumb({ items }: { items: string[] }) {
  return (
    <nav aria-label="Ruta" className="flex min-w-0 items-center gap-2.5 text-[15px] whitespace-nowrap text-ink-muted">
      {items.map((item, i) => {
        const last = i === items.length - 1;
        return (
          <span key={item} className={`flex items-center gap-2.5 ${last ? "min-w-0" : "shrink-0"}`}>
            {i > 0 && <span aria-hidden="true">›</span>}
            <span className={last ? "truncate text-ink" : undefined}>{item}</span>
          </span>
        );
      })}
    </nav>
  );
}

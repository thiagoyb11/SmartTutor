import { useState, type ReactNode } from "react";
import { Icon } from "../ui/Icon";

/** Carpeta colapsable (una unidad de estudio). Abierta: chevron hacia abajo; cerrada: hacia la izquierda. */
export function SidebarGroup({ label, defaultOpen = false, children }: { label: string; defaultOpen?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <div>
      <button onClick={() => setOpen(!open)} aria-expanded={open}
        className={`flex h-[38px] w-full items-center gap-2.5 px-2.5 text-[15px] ${open ? "font-semibold text-ink" : "text-ink-muted"}`}>
        <Icon name="folder" />
        <span className="flex-1 truncate text-left">{label}</span>
        <Icon name={open ? "chevronDown" : "chevronLeft"} size={14} strokeWidth={2} />
      </button>
      {open && <div className="flex flex-col gap-0.5 pl-[22px]">{children}</div>}
    </div>
  );
}

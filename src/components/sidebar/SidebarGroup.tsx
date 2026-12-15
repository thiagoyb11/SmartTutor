import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Icon } from "../ui/Icon";
import { resorte, transicion } from "../ui/animacion";

/** Carpeta colapsable (una unidad de estudio). Abierta: chevron hacia abajo; cerrada: hacia la izquierda. */
export function SidebarGroup({ label, defaultOpen = false, children }: { label: string; defaultOpen?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <div>
      <button onClick={() => setOpen(!open)} aria-expanded={open}
        className={`flex h-[38px] w-full items-center gap-2.5 px-2.5 text-[15px] ${open ? "font-semibold text-ink" : "text-ink-muted"}`}>
        <Icon name="folder" />
        <span className="flex-1 truncate text-left">{label}</span>
        <motion.span className="flex" initial={false} animate={{ rotate: open ? 0 : 90 }} transition={transicion}>
          <Icon name="chevronDown" size={14} strokeWidth={2} />
        </motion.span>
      </button>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div key="contenido" className="overflow-hidden"
            initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={resorte}>
            <div className="flex flex-col gap-0.5 pl-[22px]">{children}</div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

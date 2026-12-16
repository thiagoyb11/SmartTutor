import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Icon } from "../ui/Icon";
import { TextoCortado } from "../ui/TextoCortado";
import { resorte, transicion } from "../ui/animacion";

/** Carpeta colapsable (una unidad de estudio). Abierta: chevron hacia abajo; cerrada: hacia la izquierda. */
export function SidebarGroup({ label, defaultOpen = false, activo = false, onAbrir, children }: {
  label: string;
  defaultOpen?: boolean;
  /** Su vista está abierta en el panel central. */
  activo?: boolean;
  /** Si está, el nombre abre la vista de la unidad y solo el chevron pliega o despliega. */
  onAbrir?: () => void;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(defaultOpen);
  const chevron = (
    <motion.span className="flex" initial={false} animate={{ rotate: open ? 0 : 90 }} transition={transicion}>
      <Icon name="chevronDown" size={14} strokeWidth={2} />
    </motion.span>
  );
  return (
    <div>
      {onAbrir ? (
        <div className={`flex h-[38px] w-full items-center rounded-[10px] text-[15px] ${activo ? "bg-surface font-semibold text-ink shadow-pill" : open ? "font-semibold text-ink" : "text-ink-muted"}`}>
          <button onClick={() => { setOpen(true); onAbrir(); }} aria-current={activo ? "page" : undefined}
            className="flex h-full min-w-0 flex-1 items-center gap-2.5 pl-2.5 text-left">
            <Icon name="folder" />
            <TextoCortado texto={label} className="flex-1" />
          </button>
          <button onClick={() => setOpen(!open)} aria-expanded={open} aria-label={open ? "Plegar" : "Desplegar"}
            className="flex h-full items-center px-2.5">{chevron}</button>
        </div>
      ) : (
      <button onClick={() => setOpen(!open)} aria-expanded={open}
        className={`flex h-[38px] w-full items-center gap-2.5 px-2.5 text-[15px] ${open ? "font-semibold text-ink" : "text-ink-muted"}`}>
        <Icon name="folder" />
        <span className="flex-1 truncate text-left">{label}</span>
        {chevron}
      </button>
      )}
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

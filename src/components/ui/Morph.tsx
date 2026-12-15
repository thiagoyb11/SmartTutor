import { useEffect, type ComponentProps, type CSSProperties, type ReactNode } from "react";
import { motion } from "motion/react";
import { resorte, transicion } from "./animacion";

/**
 * Botón que se transforma en el modal que abre (TEC-09). El botón y la
 * tarjeta del modal comparten `layoutId`: al abrir, Motion anima la tarjeta
 * desde la caja del botón; al cerrar, el botón vuelve desde la tarjeta.
 *
 * Mientras el modal está abierto, el botón deja un lugar vacío de su mismo
 * tamaño para que nada se mueva.
 */
export function BotonMorph({ id, abierto, radio, style, ...props }: Omit<ComponentProps<typeof motion.button>, "layoutId"> & {
  /** `layoutId` compartido con el modal. */
  id: string;
  /** El modal que abre este botón está abierto. */
  abierto: boolean;
  /** Radio de los bordes en px: Motion lo corrige durante el morph si va en `style`. */
  radio: number;
}) {
  if (abierto) {
    // Un botón igual pero invisible: conserva el tamaño y el `display` del original.
    return (
      <button type="button" disabled tabIndex={-1} aria-hidden="true" className={props.className}
        style={{ borderRadius: radio, visibility: "hidden" }}>
        {props.children as ReactNode}
      </button>
    );
  }
  return <motion.button layoutId={id} transition={resorte} style={{ borderRadius: radio, ...(style as CSSProperties) }} {...props} />;
}

/** Modal centrado cuya tarjeta sale del botón `origen`. Va dentro de `<AnimatePresence>`. */
export function ModalMorph({ origen, onCerrar, cerrable = true, etiqueta, className = "", children }: {
  origen: string;
  onCerrar: () => void;
  /** Mientras algo está en curso (por ejemplo, copiar el material), no se cierra con un clic afuera. */
  cerrable?: boolean;
  /** `id` del título del modal, para `aria-labelledby`. */
  etiqueta: string;
  className?: string;
  children: ReactNode;
}) {
  useEffect(() => {
    const tecla = (e: KeyboardEvent) => { if (e.key === "Escape" && cerrable) onCerrar(); };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [cerrable, onCerrar]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-6">
      <motion.div className="absolute inset-0 bg-ink/25" onMouseDown={() => cerrable && onCerrar()}
        initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={transicion} />
      <motion.div layoutId={origen} transition={resorte} role="dialog" aria-modal="true" aria-labelledby={etiqueta}
        style={{ borderRadius: 18 }} className={`relative overflow-hidden bg-surface shadow-card ${className}`}>
        {/* El contenido entra cuando la tarjeta ya casi tiene su tamaño, para que el texto no se deforme. */}
        <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1, transition: { ...transicion, delay: 0.12 } }}
          exit={{ opacity: 0, transition: { duration: 0.08 } }} className="max-h-[calc(100vh-48px)] overflow-y-auto">
          {children}
        </motion.div>
      </motion.div>
    </div>
  );
}

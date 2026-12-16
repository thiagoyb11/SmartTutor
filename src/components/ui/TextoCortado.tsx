import { motion } from "motion/react";
import { useRef, useState } from "react";
import { createPortal } from "react-dom";

/** Lo que tarda en aparecer el tooltip, como los del sistema. */
const ESPERA_MS = 500;

/**
 * Texto de una línea que se corta con "…". Solo si está cortado, al dejar el mouse encima
 * muestra el texto completo en un tooltip blanco debajo. Va en `body` para que no lo
 * recorte el Sidebar.
 */
export function TextoCortado({ texto, className = "" }: { texto: string; className?: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const espera = useRef<number | undefined>(undefined);
  const [posicion, setPosicion] = useState<{ left: number; top: number } | null>(null);

  const entrar = () => {
    const el = ref.current;
    if (!el || el.scrollWidth <= el.clientWidth) return; // entra entero: no hace falta
    espera.current = window.setTimeout(() => {
      const r = el.getBoundingClientRect();
      setPosicion({ left: r.left - 10, top: r.bottom + 8 });
    }, ESPERA_MS);
  };

  const salir = () => {
    window.clearTimeout(espera.current);
    setPosicion(null);
  };

  // El tooltip mide 29 px de alto: el 80 % de un ítem del árbol de lecturas (36 px).
  return (
    <>
      <span ref={ref} onMouseEnter={entrar} onMouseLeave={salir} onMouseDown={salir} className={`truncate ${className}`}>{texto}</span>
      {posicion && createPortal(
        <motion.span role="tooltip" style={posicion} initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.12 }}
          className="pointer-events-none fixed z-50 h-[29px] max-w-[calc(100vw-24px)] truncate rounded-[8px] border border-line bg-surface px-2.5 text-[13px] leading-[27px] text-ink shadow-card">
          {texto}
        </motion.span>,
        document.body,
      )}
    </>
  );
}

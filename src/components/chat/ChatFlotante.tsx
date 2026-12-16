import { animate, motion, useDragControls, useMotionValue, type PanInfo } from "motion/react";
import { useCallback, useEffect, useRef, useState, type PointerEvent as PunteroReact, type ReactNode } from "react";
import { resorte } from "../ui/animacion";
import { Icon } from "../ui/Icon";

const PESTANA = { ancho: 168, alto: 36 };
const PANEL = { ancho: 380, alto: 560 };
/** Ancho de la columna; App le reserva este lugar al contenido. */
export const ANCHO_CHAT = 380;
/** Separación del borde derecho en la esquina. */
const MARGEN = 16;
const SOMBRA = "0 12px 32px rgba(15, 23, 42, 0.16)";
/** Píxeles que hay que arrastrar para soltar el chat de su esquina. */
const UMBRAL = 6;

/** Mientras se arrastra no se selecciona el texto de abajo (WebKit lo hace aunque el puntero esté capturado). */
function bloquearSeleccion(bloquear: boolean) {
  document.body.style.userSelect = bloquear ? "none" : "";
  document.body.style.webkitUserSelect = bloquear ? "none" : "";
}

/**
 * El chat del tutor. Cerrado es una pestaña, como las de un navegador, abajo a la derecha.
 * Abierto tiene dos formas, según el lugar (`columna`, ver useChatTutor):
 * - Columna: ocupa todo el alto a la derecha; App corre el contenido para dejarle lugar.
 * - Panel: crece hacia arriba desde la pestaña. Desde la barra de arriba se arrastra y queda
 *   flotante dentro de `area`; ahí el ícono de arrastre pasa a ser una X que lo devuelve a
 *   su esquina, cerrado.
 * Al cambiar de `unidad` o de forma, vuelve a su esquina.
 */
export function ChatFlotante({ area, unidad, abierto, columna, onAbrir, onCerrar, children }: {
  area: HTMLElement | null;
  unidad: string;
  abierto: boolean;
  columna: boolean;
  onAbrir: () => void;
  onCerrar: () => void;
  children: ReactNode;
}) {
  const [flotante, setFlotante] = useState(false);
  const seccion = useRef<HTMLElement>(null);
  // Desplazamiento desde la esquina; lo cambia el arrastre y vuelve a 0 al cerrar.
  const x = useMotionValue(0);
  const y = useMotionValue(0);
  const arrastre = useDragControls();
  // Límites del arrastre en píxeles, relativos a la esquina. Se calculan al empezar cada
  // arrastre: con un ref, Motion los recalcula cuando el chat cambia de tamaño y lo mueve.
  const limites = useRef({ top: 0, left: 0, right: 0, bottom: 0 });
  // El clic que llega al soltar un arrastre no tiene que abrir ni cerrar el chat.
  const recienArrastrado = useRef(false);
  const enColumna = columna && abierto;

  const volverALaEsquina = useCallback(() => {
    animate(x, 0, resorte);
    animate(y, 0, resorte);
    setFlotante(false);
  }, [x, y]);

  useEffect(volverALaEsquina, [unidad, columna, volverALaEsquina]);
  // Cerrado desde afuera (⌘J): también vuelve a la esquina.
  useEffect(() => { if (!abierto) volverALaEsquina(); }, [abierto, volverALaEsquina]);

  const empezarArrastre = (e: PunteroReact) => {
    if (!abierto || columna || !area || !seccion.current) return;
    const zona = area.getBoundingClientRect();
    const chat = seccion.current.getBoundingClientRect();
    // Desde la esquina (abajo, a MARGEN del borde derecho) puede ir hasta los bordes de la zona.
    Object.assign(limites.current, {
      left: zona.left - (zona.right - MARGEN - chat.width),
      right: MARGEN,
      top: zona.top - (zona.bottom - chat.height),
      bottom: 0,
    });
    arrastre.start(e);
  };

  // Con `offset` se sabe cuánto se movió en este arrastre; si fue poco, vuelve a la esquina.
  const alSoltar = (_: PointerEvent, { offset }: PanInfo) => {
    bloquearSeleccion(false);
    if (flotante || Math.hypot(offset.x, offset.y) > UMBRAL) setFlotante(true);
    else volverALaEsquina();
  };

  const alHacerClic = () => {
    if (recienArrastrado.current) {
      recienArrastrado.current = false;
      return;
    }
    if (!abierto) onAbrir();
    else if (!columna && !flotante) onCerrar();
  };

  return (
    <motion.section ref={seccion} aria-label="Tutor"
      drag dragControls={arrastre} dragListener={false} dragMomentum={false} dragElastic={0} dragConstraints={limites.current}
      onDragStart={() => { recienArrastrado.current = true; bloquearSeleccion(true); }} onDragEnd={alSoltar}
      // La sombra es la misma en todas las formas, como en el Sidebar: no aparece ni desaparece.
      style={{ x, y, boxShadow: SOMBRA }}
      initial={false}
      animate={enColumna
        ? { width: ANCHO_CHAT, height: "100%", right: 0, borderRadius: "0px 0px 0px 0px" }
        : {
            width: abierto ? PANEL.ancho : PESTANA.ancho,
            height: abierto ? PANEL.alto : PESTANA.alto,
            right: MARGEN,
            borderRadius: flotante ? "14px 14px 14px 14px" : "12px 12px 0px 0px",
          }}
      transition={resorte}
      className={`absolute bottom-0 z-30 flex flex-col overflow-hidden border-line bg-chat ${
        enColumna ? "border-l" : `max-h-[calc(100%-16px)] max-w-[calc(100%-32px)] border ${flotante ? "" : "border-b-0"}`}`}>
      {/* Barra de arriba: abre o cierra el chat; en el panel, desde acá se arrastra. */}
      <div role="button" tabIndex={0} aria-expanded={abierto}
        onPointerDown={empezarArrastre} onClick={alHacerClic}
        onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), alHacerClic())}
        className={`flex shrink-0 items-center gap-2 px-3.5 text-[13.5px] font-semibold select-none ${enColumna ? "h-11" : "h-9"} ${abierto ? "border-b border-line" : "hover:bg-black/[0.03]"}`}>
        <Icon name="chat" size={15} />
        Tutor
        {abierto && (columna || flotante
          ? <button aria-label="Cerrar el chat" onPointerDown={(e) => e.stopPropagation()} onClick={(e) => { e.stopPropagation(); onCerrar(); }}
              className="ml-auto flex size-6 items-center justify-center rounded-[6px] text-ink-muted hover:bg-black/[0.06] hover:text-ink">
              <Icon name="cerrar" size={14} />
            </button>
          : <span aria-hidden="true" title="Arrastrá para moverlo" className="ml-auto flex size-6 cursor-grab items-center justify-center text-ink-faint">
              <Icon name="arrastrar" size={14} />
            </span>)}
      </div>
      {/* El chat queda montado cerrado, para no perder la conversación. */}
      <div inert={!abierto} className="flex min-h-0 flex-1 flex-col">{children}</div>
    </motion.section>
  );
}

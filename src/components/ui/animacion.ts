import type { Transition } from "motion/react";

/**
 * Animaciones de la interfaz (TEC-09): cortas, sutiles y todas con Motion.
 * "Reducir movimiento" lo respeta `<MotionConfig reducedMotion="user">` en App.
 */

/** Curva de desaceleración común. */
export const SUAVE = [0.2, 0, 0, 1] as const;

/** Entradas y salidas de contenido: fundidos, desplazamientos chicos. */
export const transicion: Transition = { duration: 0.2, ease: SUAVE };

/** Morph de botón a modal y cambios de tamaño: un resorte sin rebote visible. */
export const resorte: Transition = { type: "spring", bounce: 0.12, duration: 0.42 };

/** Contenido que aparece (vista nueva, mensaje, aviso): fundido y una subida de 4 px. */
export const aparecer = {
  initial: { opacity: 0, y: 4 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0 },
  transition: transicion,
} as const;

import { useCallback, useEffect, useRef, useState } from "react";

const CLAVE = "smarttutor.barraLateralFija";
/** Margen para pasar del botón a la barra (o salir un instante) sin que se cierre. */
const ESPERA_CIERRE_MS = 250;

/**
 * Estado de la barra lateral, como en Claude Desktop:
 * - fija: ocupa su lugar y el contenido se achica; se alterna con el botón o ⌘B.
 * - asomada: con la barra oculta, el hover sobre el botón la muestra encima
 *   del contenido, sin cambiarle el tamaño, mientras el cursor siga sobre ella.
 */
export function useBarraLateral() {
  const [fija, setFija] = useState(() => localStorage.getItem(CLAVE) !== "no");
  const [asomada, setAsomada] = useState(false);
  const cierre = useRef<number | undefined>(undefined);

  const cancelarCierre = () => window.clearTimeout(cierre.current);

  const alternar = useCallback(() => {
    cancelarCierre();
    setAsomada(false);
    setFija((f) => {
      localStorage.setItem(CLAVE, f ? "no" : "si");
      return !f;
    });
  }, []);

  /** El cursor entró al botón o a la barra asomada. */
  const entrar = useCallback(() => {
    cancelarCierre();
    setAsomada(true);
  }, []);

  /** El cursor salió: se cierra si no vuelve enseguida. */
  const salir = useCallback(() => {
    cancelarCierre();
    cierre.current = window.setTimeout(() => setAsomada(false), ESPERA_CIERRE_MS);
  }, []);

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "b") {
        e.preventDefault();
        alternar();
      }
    };
    window.addEventListener("keydown", tecla);
    return () => { window.removeEventListener("keydown", tecla); cancelarCierre(); };
  }, [alternar]);

  return { fija, asomada: asomada && !fija, alternar, entrar, salir };
}

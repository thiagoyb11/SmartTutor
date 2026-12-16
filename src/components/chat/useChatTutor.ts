import { useCallback, useEffect, useState } from "react";

const CLAVE = "smarttutor.chatAbierto";
/** Desde este ancho de la zona de contenido el chat abierto es una columna; por debajo, un panel flotante. */
export const ANCHO_COLUMNA = 1240;

/**
 * Estado del chat del tutor que comparten App y ChatFlotante: si está abierto (se recuerda
 * entre sesiones), si hay lugar para mostrarlo como columna y el atajo ⌘J.
 */
export function useChatTutor(area: HTMLElement | null) {
  const [abierto, setAbierto] = useState(() => localStorage.getItem(CLAVE) === "si");
  const [columna, setColumna] = useState(false);

  const cambiar = useCallback((valor: boolean) => {
    localStorage.setItem(CLAVE, valor ? "si" : "no");
    setAbierto(valor);
  }, []);

  // Mide la zona de contenido: cambia con la ventana y al abrir o cerrar el Sidebar.
  useEffect(() => {
    if (!area) return;
    const observador = new ResizeObserver(([e]) => setColumna(e.contentRect.width >= ANCHO_COLUMNA));
    observador.observe(area);
    return () => observador.disconnect();
  }, [area]);

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "j") {
        e.preventDefault();
        cambiar(!abierto);
      }
    };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [abierto, cambiar]);

  return { abierto, columna, abrir: () => cambiar(true), cerrar: () => cambiar(false) };
}

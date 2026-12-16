import { useCallback, useEffect, useState } from "react";

const CLAVE = "smarttutor.panelTutorVisible";

/** Mostrar u ocultar el chat del tutor, con el botón de la TopBar o ⌘J. Se recuerda entre sesiones. */
export function usePanelTutor() {
  const [visible, setVisible] = useState(() => localStorage.getItem(CLAVE) !== "no");

  const alternar = useCallback(() => {
    setVisible((v) => {
      localStorage.setItem(CLAVE, v ? "no" : "si");
      return !v;
    });
  }, []);

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "j") {
        e.preventDefault();
        alternar();
      }
    };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [alternar]);

  return { visible, alternar };
}

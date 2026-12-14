import type { ErrorApp } from "../../api";

/** Texto del error de conexión que se muestra en la fila del agente (CU-03). */
export function mensajeError(error: ErrorApp, nombre: string): string {
  switch (error.tipo) {
    case "NoEncontrado": return `No se encontró ${nombre}.`;
    case "SinSesion": return `Iniciá sesión en ${nombre} desde la terminal y volvé a intentar.`;
    case "Agente": return error.detalle.mensaje;
    case "Io": return `No se pudo guardar la configuración: ${error.detalle}`;
    default: return `No se pudo conectar ${nombre}.`;
  }
}

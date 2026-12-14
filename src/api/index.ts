// Única puerta del front hacia el backend (TEC-02).
// Los componentes importan desde acá: nunca llaman a `invoke` ni importan
// `./bindings` directamente. Para la versión web se reemplaza este módulo
// (fetch / WebSocket) y la UI no cambia.
//
// `./bindings.ts` lo genera tauri-specta desde Rust (`cargo test` o al
// arrancar en desarrollo). No se edita a mano.
//
// - Commands: pedidos → funciones de este módulo.
// - Channels: streaming del agente → `Channel<T>` como argumento del command.
// - Events: cambios de estado → `escuchar*` de este módulo.
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { commands } from "./bindings";
import type { AgenteConectado, ErrorApp, EstadoAgentes, InfoAgente, Modelo, Pong, TipoAgente } from "./bindings";

export type { AgenteConectado, ErrorApp, EstadoAgentes, InfoAgente, Modelo, Pong, TipoAgente };

/** Resultado de un command que puede fallar con un error de la app. */
export type Resultado<T> =
  | { status: "ok"; data: T }
  | { status: "error"; error: ErrorApp };

export function ping(from: string): Promise<Pong> {
  return commands.ping(from);
}

// Agente (HU-01): todos devuelven el estado completo de los agentes.

export function prepararEntorno(): Promise<Resultado<EstadoAgentes>> {
  return commands.prepararEntorno();
}

/** `ruta`: ejecutable elegido por el Estudiante; sin ella, el backend lo busca. */
export function conectarAgente(tipo: TipoAgente, ruta: string | null = null): Promise<Resultado<EstadoAgentes>> {
  return commands.conectarAgente(tipo, ruta);
}

export function desconectarAgente(): Promise<Resultado<EstadoAgentes>> {
  return commands.desconectarAgente();
}

/** `null`: el modelo predeterminado del agente. */
export function elegirModelo(modelo: string | null): Promise<Resultado<EstadoAgentes>> {
  return commands.elegirModelo(modelo);
}

/** Selector de archivo para indicar la ruta del ejecutable (CU-03 p.2.1). */
export async function elegirEjecutable(): Promise<string | null> {
  const ruta = await open({ multiple: false, directory: false, title: "Ruta del ejecutable" });
  return typeof ruta === "string" ? ruta : null;
}

/** Abre un enlace en el navegador del sistema. */
export function abrirEnlace(url: string): Promise<void> {
  return openUrl(url);
}

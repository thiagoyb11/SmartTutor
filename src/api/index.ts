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
import { commands } from "./bindings";
import type { ErrorApp, Pong } from "./bindings";

export type { ErrorApp, Pong };

/** Resultado de un command que puede fallar con un error de la app. */
export type Resultado<T> =
  | { status: "ok"; data: T }
  | { status: "error"; error: ErrorApp };

export function ping(from: string): Promise<Pong> {
  return commands.ping(from);
}

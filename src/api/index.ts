// Única puerta del front hacia el backend.
// Los componentes importan desde acá y nunca llaman a `invoke` directamente:
// para la versión web se reemplaza este módulo (fetch / WebSocket) y la UI no cambia.
import { invoke } from "@tauri-apps/api/core";

export interface Pong {
  message: string;
  backend_version: string;
}

export function ping(from: string): Promise<Pong> {
  return invoke<Pong>("ping", { from });
}

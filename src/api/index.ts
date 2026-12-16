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
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { commands } from "./bindings";
import type {
  AgenteConectado, ArchivoMaterial, DatosUnidad, ErrorApp, EstadoAgentes, InfoAgente, Modelo, Pong,
  RevisionMaterial, TipoAgente, TipoUnidad, Unidad,
} from "./bindings";

export type {
  AgenteConectado, ArchivoMaterial, DatosUnidad, ErrorApp, EstadoAgentes, InfoAgente, Modelo, Pong,
  RevisionMaterial, TipoAgente, TipoUnidad, Unidad,
};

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

// Unidades de estudio (HU-03, HU-05).

export function listarUnidades(): Promise<Resultado<Unidad[]>> {
  return commands.listarUnidades();
}

/** Separa lo soltado o elegido en material aceptado y rechazado (recorre carpetas). */
export function revisarMaterial(rutas: string[]): Promise<RevisionMaterial> {
  return commands.revisarMaterial(rutas);
}

/** "Cargar material": crea la carpeta, copia el material y guarda los metadatos. */
export function crearUnidad(datos: DatosUnidad, archivos: ArchivoMaterial[]): Promise<Resultado<Unidad>> {
  return commands.crearUnidad(datos, archivos);
}

/** Selector de archivos del material (CU-01 p.2). */
export async function elegirArchivosMaterial(): Promise<string[]> {
  const rutas = await open({ multiple: true, directory: false, title: "Elegir archivos" });
  return Array.isArray(rutas) ? rutas : rutas ? [rutas] : [];
}

/** Archivos o carpetas soltados sobre la ventana. Devuelve la función para dejar de escuchar. */
export function escucharArchivosSoltados(eventos: {
  onSobre: (encima: boolean) => void;
  onSoltar: (rutas: string[]) => void;
}): Promise<() => void> {
  return getCurrentWebview().onDragDropEvent(({ payload }) => {
    if (payload.type === "enter" || payload.type === "over") eventos.onSobre(true);
    else if (payload.type === "leave") eventos.onSobre(false);
    else { eventos.onSobre(false); eventos.onSoltar(payload.paths); }
  });
}

// Inicialización del plan (HU-06).

import { events } from "./bindings";
import type { PasoInicializacion, Plan, PreguntaInicio, RespuestaInicio, Subtema, Tema } from "./bindings";
export type { PasoInicializacion, Plan, PreguntaInicio, RespuestaInicio, Subtema, Tema };

export function inicializarPlan(unidad: string): Promise<Resultado<null>> {
  return commands.inicializarPlan(unidad);
}

export function responderInicializacion(unidad: string, respuestas: RespuestaInicio[]): Promise<Resultado<null>> {
  return commands.responderInicializacion(unidad, respuestas);
}

export function cancelarInicializacion(unidad: string): Promise<Resultado<null>> {
  return commands.cancelarInicializacion(unidad);
}

// Lecturas y panel de la unidad (HU-08).

import type { EstadoSubtema, Factor, FilaLog, Repaso, VistaUnidad } from "./bindings";
export type { EstadoSubtema, Factor, FilaLog, Repaso, VistaUnidad };

/** Plan, repasos, historial y lecturas disponibles; valida study/ entero. */
export function leerUnidad(unidad: string): Promise<Resultado<VistaUnidad>> {
  return commands.leerUnidad(unidad);
}

/** Markdown de la lectura de un subtema, sin frontmatter. */
export function leerLectura(unidad: string, subtema: string): Promise<Resultado<string>> {
  return commands.leerLectura(unidad, subtema);
}

/** Pasos de la inicialización de una unidad. Devuelve la función para dejar de escuchar. */
export function escucharInicializacion(unidad: string, alPaso: (paso: PasoInicializacion) => void): Promise<() => void> {
  return events.eventoInicializacion.listen((e) => {
    if (e.payload.unidad === unidad) alPaso(e.payload.paso);
  });
}

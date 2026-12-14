import { useEffect, useState } from "react";
import {
  crearUnidad, elegirArchivosMaterial, escucharArchivosSoltados, revisarMaterial,
  type ArchivoMaterial, type ErrorApp, type TipoUnidad, type Unidad,
} from "../../api";

const tipos: { valor: TipoUnidad; etiqueta: string }[] = [
  { valor: "Materia", etiqueta: "Materia" },
  { valor: "Tema", etiqueta: "Tema" },
  { valor: "UnidadTematica", etiqueta: "Unidad temática" },
  { valor: "Otro", etiqueta: "Otro" },
];

const LARGO_MAXIMO = 80;
const campo = "h-9 w-full rounded-[8px] border border-line bg-surface px-3 text-[14px] text-ink outline-none focus:border-[#2563EB]";

function hoy(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

function mensaje(error: ErrorApp): string {
  switch (error.tipo) {
    case "NombreInvalido": return "Ingresá un nombre que no use otra unidad de estudio.";
    case "FechaInvalida": return "La fecha del examen tiene que ser de hoy en adelante.";
    case "SinArchivos": return "Agregá al menos un archivo de material.";
    case "ArchivosNoAdmitidos": return `Hay archivos que no son material de estudio: ${error.detalle.archivos.join(", ")}.`;
    case "CopiaFallida": return "No se pudo copiar el material.";
    case "Io": return `No se pudo leer la carpeta de unidades: ${error.detalle}`;
    default: return "No se pudo crear la unidad de estudio.";
  }
}

/** Formulario de CU-01: nombre, tipo, fecha del examen y material. */
export function AgregarUnidadModal({ nombresUsados, onCerrar, onCreada }: {
  /** Nombres de las unidades existentes, para avisar antes de enviar (HU-04). */
  nombresUsados: string[];
  onCerrar: () => void;
  onCreada: (unidad: Unidad) => void;
}) {
  const [nombre, setNombre] = useState("");
  const [tipo, setTipo] = useState<TipoUnidad | "">("");
  const [fecha, setFecha] = useState("");
  const [archivos, setArchivos] = useState<ArchivoMaterial[]>([]);
  /** Último lote con archivos rechazados, esperando "Quitar y continuar" o "Volver". */
  const [pendiente, setPendiente] = useState<{ aceptados: ArchivoMaterial[]; rechazados: ArchivoMaterial[] } | null>(null);
  const [encima, setEncima] = useState(false);
  const [cargando, setCargando] = useState(false);
  const [error, setError] = useState<ErrorApp | null>(null);

  const nombreLimpio = nombre.trim();
  const nombreRepetido = nombresUsados.some((n) => n.trim().toLowerCase() === nombreLimpio.toLowerCase());
  const nombreInvalido = nombreLimpio !== "" && (nombreRepetido || nombreLimpio.length > LARGO_MAXIMO);
  const puedeCargar = nombreLimpio !== "" && !nombreInvalido && archivos.length > 0 && !pendiente && !cargando;

  function sumar(nuevos: ArchivoMaterial[]) {
    setArchivos((actuales) => {
      const vistos = new Set(actuales.map((a) => a.origen));
      return [...actuales, ...nuevos.filter((a) => !vistos.has(a.origen))];
    });
  }

  async function agregar(rutas: string[]) {
    if (rutas.length === 0) return;
    const revision = await revisarMaterial(rutas);
    if (revision.rechazados.length > 0) setPendiente(revision);
    else sumar(revision.aceptados);
  }

  // Arrastrar y soltar: Tauri entrega las rutas reales de los archivos y carpetas.
  useEffect(() => {
    let dejar: (() => void) | undefined;
    let activo = true;
    escucharArchivosSoltados({ onSobre: setEncima, onSoltar: (rutas) => { if (!pendiente) agregar(rutas); } })
      .then((f) => { if (activo) dejar = f; else f(); });
    return () => { activo = false; dejar?.(); };
  }, [pendiente]);

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => { if (e.key === "Escape" && !cargando) onCerrar(); };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [cargando, onCerrar]);

  async function cargar() {
    setCargando(true);
    setError(null);
    const r = await crearUnidad({ nombre: nombreLimpio, tipo: tipo || null, fecha_examen: fecha || null }, archivos);
    setCargando(false);
    if (r.status === "ok") onCreada(r.data);
    else setError(r.error);
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-ink/30 p-6" onMouseDown={(e) => { if (e.target === e.currentTarget && !cargando) onCerrar(); }}>
      <div role="dialog" aria-modal="true" aria-labelledby="agregar-unidad"
        className="flex max-h-full w-[520px] flex-col gap-4 overflow-y-auto rounded-panel bg-surface p-6 shadow-card">
        <h2 id="agregar-unidad" className="text-[19px] font-bold">Agregar unidad de estudio</h2>

        <label className="flex flex-col gap-1.5 text-[13px] font-medium text-ink-soft">
          Nombre
          <input autoFocus className={campo} value={nombre} maxLength={LARGO_MAXIMO + 20}
            onChange={(e) => setNombre(e.target.value)} placeholder="Ej.: Sistemas Operativos — Parcial 1"
            aria-invalid={nombreInvalido} />
          {nombreInvalido && <span className="font-normal text-alert">Ingresá un nombre que no use otra unidad de estudio.</span>}
        </label>

        <div className="flex gap-3">
          <label className="flex flex-1 flex-col gap-1.5 text-[13px] font-medium text-ink-soft">
            Tipo <span className="sr-only">(opcional)</span>
            <select className={campo} value={tipo} onChange={(e) => setTipo(e.target.value as TipoUnidad | "")}>
              <option value="">Sin especificar</option>
              {tipos.map((t) => <option key={t.valor} value={t.valor}>{t.etiqueta}</option>)}
            </select>
          </label>
          <label className="flex flex-1 flex-col gap-1.5 text-[13px] font-medium text-ink-soft">
            Fecha del examen
            <input type="date" className={campo} min={hoy()} value={fecha} onChange={(e) => setFecha(e.target.value)} />
          </label>
        </div>

        <div className="flex flex-col gap-1.5">
          <span className="text-[13px] font-medium text-ink-soft">Material</span>
          <div className={`flex flex-col items-center gap-2 rounded-card border-2 border-dashed px-4 py-6 text-center text-[13.5px] ${encima ? "border-[#2563EB] bg-select" : "border-line bg-canvas"}`}>
            <p className="text-ink-muted">Arrastrá acá tus archivos o carpetas</p>
            <button onClick={async () => agregar(await elegirArchivosMaterial())} disabled={!!pendiente}
              className="h-8 rounded-[8px] border border-line bg-surface px-3.5 text-[13px] font-medium text-ink-soft hover:bg-control">
              Elegir archivos
            </button>
            <p className="text-[12px] text-ink-faint">PDF, PPTX, Keynote, DOCX, Markdown, LaTeX, TXT, notebooks y código</p>
          </div>

          {pendiente && (
            <div role="alert" className="flex flex-col gap-2 rounded-[10px] bg-notice-bg px-3.5 py-3 text-[13px] text-notice-ink">
              <p className="font-medium">Estos archivos no son material de estudio:</p>
              <ul className="max-h-28 list-disc overflow-y-auto pl-5">
                {pendiente.rechazados.map((a) => <li key={a.origen} className="break-all">{a.destino}</li>)}
              </ul>
              <div className="flex gap-2">
                <button className="h-8 rounded-[8px] bg-[#2563EB] px-3 font-semibold text-white"
                  onClick={() => { sumar(pendiente.aceptados); setPendiente(null); }}>Quitar y continuar</button>
                <button className="h-8 rounded-[8px] border border-line bg-surface px-3 font-medium text-ink-soft"
                  onClick={() => setPendiente(null)}>Volver</button>
              </div>
            </div>
          )}

          {archivos.length > 0 && (
            <ul className="flex max-h-40 flex-col divide-y divide-line overflow-y-auto rounded-[10px] border border-line">
              {archivos.map((a) => (
                <li key={a.origen} className="flex items-center gap-2 px-3 py-1.5 text-[13px]">
                  <span className="flex-1 truncate" title={a.origen}>{a.destino}</span>
                  <button aria-label={`Quitar ${a.destino}`} className="text-ink-faint hover:text-alert"
                    onClick={() => setArchivos(archivos.filter((x) => x.origen !== a.origen))}>✕</button>
                </li>
              ))}
            </ul>
          )}
        </div>

        {error && <p role="alert" className="rounded-[10px] bg-alert-bg px-3.5 py-2.5 text-[13px] text-alert">{mensaje(error)}</p>}

        <div className="flex justify-end gap-2 pt-1">
          <button onClick={onCerrar} disabled={cargando}
            className="h-9 rounded-[8px] border border-line bg-surface px-4 text-[14px] font-medium text-ink-soft hover:bg-control">Cancelar</button>
          <button onClick={cargar} disabled={!puedeCargar}
            className="h-9 rounded-[8px] bg-[#2563EB] px-4 text-[14px] font-semibold text-white hover:bg-[#1D4ED8] disabled:opacity-50">
            {cargando ? "Copiando material..." : "Cargar material"}
          </button>
        </div>
      </div>
    </div>
  );
}

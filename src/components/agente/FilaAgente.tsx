import { useState } from "react";
import {
  abrirEnlace, conectarAgente, desconectarAgente, elegirEjecutable, elegirModelo,
  type AgenteConectado, type ErrorApp, type EstadoAgentes, type InfoAgente, type Resultado,
} from "../../api";
import { Icon } from "../ui/Icon";
import { mensajeError } from "./mensajes";

const botonPrimario = "h-8 rounded-[8px] bg-[#2563EB] px-3.5 text-[13px] font-semibold text-white hover:bg-[#1D4ED8] disabled:opacity-50";
const botonSecundario = "h-8 rounded-[8px] border border-line bg-surface px-3.5 text-[13px] font-medium text-ink-soft hover:bg-control disabled:opacity-50";

/** Fila de un agente en Configuración: [LOGO, NOMBRE … [CONECTAR]] o, conectado, [modelo ▾] [DESCONECTAR]. */
export function FilaAgente({ info, conectado, errorInicial, onCambio }: {
  info: InfoAgente;
  conectado: AgenteConectado | null;
  /** Problema del agente guardado al arrancar (por ejemplo, se cerró la sesión). */
  errorInicial: ErrorApp | null;
  onCambio: (estado: EstadoAgentes) => void;
}) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<ErrorApp | null>(errorInicial);

  async function ejecutar(accion: () => Promise<Resultado<EstadoAgentes>>) {
    setOcupado(true);
    const r = await accion();
    setOcupado(false);
    if (r.status === "ok") { setError(null); onCambio(r.data); } else setError(r.error);
  }

  async function indicarRuta() {
    const ruta = await elegirEjecutable();
    if (ruta) await ejecutar(() => conectarAgente(info.tipo, ruta));
  }

  return (
    <div className="flex flex-col gap-3 px-5 py-4">
      <div className="flex items-center gap-3.5">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-[10px] bg-control text-ink-accent">
          <Icon name="terminal" size={20} />
        </span>
        <div className="flex-1">
          <p className="text-[15px] font-semibold">{info.nombre}</p>
          {conectado && <p className="text-[12.5px] text-ink-faint">Agente listo: {info.nombre}</p>}
        </div>
        {conectado ? (
          <>
            <select aria-label="Modelo" value={conectado.modelo ?? ""} disabled={ocupado}
              onChange={(e) => ejecutar(() => elegirModelo(e.target.value || null))}
              className="h-8 rounded-[8px] border border-line bg-surface px-2 text-[13px] text-ink-soft">
              <option value="">Predeterminado</option>
              {info.modelos.map((m) => <option key={m.id} value={m.id}>{m.nombre}</option>)}
            </select>
            <button className={botonSecundario} disabled={ocupado} onClick={() => ejecutar(desconectarAgente)}>Desconectar</button>
          </>
        ) : (
          <button className={botonPrimario} disabled={ocupado} onClick={() => ejecutar(() => conectarAgente(info.tipo))}>
            {ocupado ? "Conectando..." : error ? "Reintentar" : "Conectar"}
          </button>
        )}
      </div>

      {error && !conectado && (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-[10px] bg-alert-bg px-3.5 py-2.5 text-[13px] text-alert" role="alert">
          <span className="flex-1">{mensajeError(error, info.nombre)}</span>
          {error.tipo === "NoEncontrado" && (
            <>
              <button className="font-medium underline" onClick={() => abrirEnlace(info.instalacion)}>Cómo instalarlo</button>
              <button className="font-medium underline" disabled={ocupado} onClick={indicarRuta}>Indicar ruta del ejecutable</button>
            </>
          )}
        </div>
      )}
    </div>
  );
}

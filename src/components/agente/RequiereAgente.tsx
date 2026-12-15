import type { ReactNode } from "react";
import { ModalMorph } from "../ui/Morph";

/** Tarjeta chica que pide conectar un proveedor y lleva a Configuración. */
export function TarjetaConectarProveedor({ onIrAConfiguracion, sinMarco = false }: {
  onIrAConfiguracion: () => void;
  /** Dentro de un modal: el fondo, la sombra y el rol de diálogo los pone el modal. */
  sinMarco?: boolean;
}) {
  return (
    <div role={sinMarco ? undefined : "dialog"} aria-labelledby={sinMarco ? undefined : "requiere-agente"}
      className={`flex max-w-[280px] flex-col items-center gap-3 px-5 py-4 text-center ${sinMarco ? "" : "rounded-card bg-surface shadow-card"}`}>
      <p id="requiere-agente" className="text-[14px] font-semibold">Conectá un proveedor</p>
      <p className="text-[13px] text-ink-muted">Esta sección necesita un agente. Conectalo en Configuración.</p>
      <button onClick={onIrAConfiguracion}
        className="h-8 rounded-[8px] bg-[#2563EB] px-3.5 text-[13px] font-semibold text-white hover:bg-[#1D4ED8]">
        Ir a Configuración
      </button>
    </div>
  );
}

/**
 * Sección que necesita un agente. Sin agente conectado se ve en gris, no se
 * puede usar y muestra un modal chico que lleva a Configuración (HU-01).
 */
export function RequiereAgente({ conectado, onIrAConfiguracion, className = "", children }: {
  conectado: boolean;
  onIrAConfiguracion: () => void;
  className?: string;
  children: ReactNode;
}) {
  if (conectado) return <>{children}</>;
  return (
    <div className={`relative ${className}`}>
      <div inert className="flex h-full w-full opacity-40 grayscale">{children}</div>
      <div className="absolute inset-0 flex items-center justify-center p-4">
        <TarjetaConectarProveedor onIrAConfiguracion={onIrAConfiguracion} />
      </div>
    </div>
  );
}

/** La misma tarjeta como modal, para acciones que necesitan un agente (por ejemplo, "+"); sale del botón `origen`. */
export function ModalConectarProveedor({ origen, onIrAConfiguracion, onCerrar }: { origen: string; onIrAConfiguracion: () => void; onCerrar: () => void }) {
  return (
    <ModalMorph origen={origen} onCerrar={onCerrar} etiqueta="requiere-agente">
      <TarjetaConectarProveedor onIrAConfiguracion={onIrAConfiguracion} sinMarco />
    </ModalMorph>
  );
}

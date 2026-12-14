import type { ReactNode } from "react";

/** Tarjeta chica que pide conectar un proveedor y lleva a Configuración. */
export function TarjetaConectarProveedor({ onIrAConfiguracion }: { onIrAConfiguracion: () => void }) {
  return (
    <div role="dialog" aria-labelledby="requiere-agente" className="flex max-w-[280px] flex-col items-center gap-3 rounded-card bg-surface px-5 py-4 text-center shadow-card">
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

/** La misma tarjeta como modal, para acciones que necesitan un agente (por ejemplo, "+"). */
export function ModalConectarProveedor({ onIrAConfiguracion, onCerrar }: { onIrAConfiguracion: () => void; onCerrar: () => void }) {
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-ink/20 p-6"
      onMouseDown={(e) => { if (e.target === e.currentTarget) onCerrar(); }}>
      <TarjetaConectarProveedor onIrAConfiguracion={onIrAConfiguracion} />
    </div>
  );
}

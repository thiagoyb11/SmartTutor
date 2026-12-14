import type { EstadoAgentes } from "../../api";
import { FilaAgente } from "./FilaAgente";

/** Configuración de la app. Por ahora, solo los agentes (HU-01). */
export function ConfiguracionView({ estado, onCambio }: { estado: EstadoAgentes; onCambio: (estado: EstadoAgentes) => void }) {
  return (
    <div className="mx-auto flex max-w-[680px] flex-col gap-6">
      <h1 className="text-[26px] font-bold tracking-tight">Configuración</h1>
      <section className="flex flex-col gap-2">
        <h2 className="text-[15px] font-semibold">Agentes</h2>
        <p className="text-[13.5px] text-ink-muted">
          SmartTutor usa tu propio agente y tu cuenta: la app nunca pide ni guarda credenciales.
        </p>
        <div className="mt-1 divide-y divide-line rounded-card bg-surface shadow-card">
          {estado.disponibles.map((info) => (
            <FilaAgente key={info.tipo} info={info} onCambio={onCambio}
              conectado={estado.conectado?.tipo === info.tipo ? estado.conectado : null}
              errorInicial={estado.problema?.tipo === info.tipo ? estado.problema.error : null} />
          ))}
        </div>
      </section>
    </div>
  );
}

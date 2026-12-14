import { LogoAnimado } from "./LogoAnimado";

/** Se ve mientras el backend carga la configuración y verifica el agente (HU-01). */
export function PantallaCarga() {
  return (
    <div data-tauri-drag-region className="flex h-full flex-col items-center justify-center gap-6 bg-canvas">
      <LogoAnimado />
      <p className="text-[15px] font-medium text-ink-muted" role="status">Preparando entorno...</p>
    </div>
  );
}

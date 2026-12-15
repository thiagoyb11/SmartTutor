import { Icon } from "../ui/Icon";

/**
 * Botón para fijar u ocultar la barra lateral. Queda siempre en el mismo
 * lugar, esté la barra abierta o no: centrado en vertical con los semáforos
 * de macOS y con la TopBar (centro en y=22; top = 22 − 15) y centrado en el
 * ancho de la barra ((272 − 30) / 2 = 121).
 */
export function BotonBarraLateral({ fija, onAlternar, onEntrar, onSalir }: {
  fija: boolean;
  onAlternar: () => void;
  onEntrar: () => void;
  onSalir: () => void;
}) {
  const etiqueta = fija ? "Ocultar barra lateral" : "Mostrar barra lateral";
  return (
    <button onClick={onAlternar} aria-label={etiqueta} aria-expanded={fija} aria-keyshortcuts="Meta+B"
      onMouseEnter={fija ? undefined : onEntrar} onMouseLeave={fija ? undefined : onSalir}
      className="group fixed top-[7px] left-[121px] z-50 flex size-[30px] items-center justify-center rounded-[8px] text-ink-muted hover:bg-black/[0.06] hover:text-ink">
      <Icon name="sidebar" size={18} />
      <span role="tooltip"
        className="pointer-events-none absolute top-[calc(100%+6px)] left-0 flex items-center gap-2 rounded-[7px] bg-ink px-2.5 py-1 text-[12.5px] whitespace-nowrap text-white opacity-0 transition-opacity delay-500 group-hover:opacity-100 motion-reduce:transition-none">
        {etiqueta}<span className="text-white/60">⌘B</span>
      </span>
    </button>
  );
}

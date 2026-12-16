import { Icon } from "../ui/Icon";

/** Botón de la TopBar para mostrar u ocultar el chat; espejo de BotonBarraLateral. */
export function BotonTutor({ visible, onAlternar }: { visible: boolean; onAlternar: () => void }) {
  const etiqueta = visible ? "Ocultar tutor" : "Mostrar tutor";
  return (
    <button onClick={onAlternar} aria-label={etiqueta} aria-expanded={visible} aria-keyshortcuts="Meta+J"
      className="group relative flex size-[30px] shrink-0 items-center justify-center rounded-[8px] text-ink-muted hover:bg-black/[0.06] hover:text-ink">
      <Icon name="panelDerecho" size={18} />
      <span role="tooltip"
        className="pointer-events-none absolute top-[calc(100%+6px)] right-0 z-50 flex items-center gap-2 rounded-[7px] bg-ink px-2.5 py-1 text-[12.5px] whitespace-nowrap text-white opacity-0 transition-opacity delay-500 group-hover:opacity-100 motion-reduce:transition-none">
        {etiqueta}<span className="text-white/60">⌘J</span>
      </span>
    </button>
  );
}

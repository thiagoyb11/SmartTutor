import { Icon } from "../ui/Icon";

export function SidebarSearch({ onOpen }: { onOpen?: () => void }) {
  return (
    <button onClick={onOpen} className="flex h-[38px] w-full items-center gap-2.5 rounded-[10px] px-2.5 text-[15px] text-ink-muted hover:bg-white/50">
      <Icon name="search" />
      <span>Buscar</span>
      <kbd className="ml-1 rounded-md bg-track px-1.5 py-0.5 font-sans text-xs text-ink-muted">⌘K</kbd>
    </button>
  );
}

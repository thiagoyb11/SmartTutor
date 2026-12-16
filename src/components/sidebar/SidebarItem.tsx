import type { ReactNode } from "react";
import { Icon, type IconName } from "../ui/Icon";
import { TextoCortado } from "../ui/TextoCortado";

/** Fila navegable del sidebar. `active` la dibuja como la píldora blanca del diseño. */
export function SidebarItem({ label, icon, leading, trailing, active = false, nested = false, onClick }: {
  label: string;
  icon?: IconName;
  leading?: ReactNode;
  trailing?: ReactNode;
  active?: boolean;
  nested?: boolean;
  onClick?: () => void;
}) {
  return (
    <button onClick={onClick} aria-current={active ? "page" : undefined}
      className={`flex w-full items-center gap-2.5 rounded-[10px] px-2.5 text-left ${nested ? "h-9 text-[14.5px]" : "h-[38px] text-[15px]"} ${active
        ? "bg-surface font-medium text-ink shadow-pill"
        : "text-ink-muted hover:bg-white/50"}`}>
      {icon && <Icon name={icon} />}
      {leading}
      <TextoCortado texto={label} className="flex-1" />
      {trailing}
    </button>
  );
}

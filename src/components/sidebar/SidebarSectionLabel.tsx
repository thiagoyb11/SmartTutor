import type { ReactNode } from "react";

export function SidebarSectionLabel({ children, action }: { children: string; action?: ReactNode }) {
  return (
    <div className="flex items-center justify-between pt-[22px] pr-1 pb-2 pl-2.5 text-[13px] text-ink-faint">
      <span>{children}</span>
      {action}
    </div>
  );
}

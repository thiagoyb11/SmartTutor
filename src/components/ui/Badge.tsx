import type { ReactNode } from "react";

type BadgeVariant = "count" | "alert";

const variants: Record<BadgeVariant, string> = {
  /** Contador redondo, p. ej. repasos pendientes en "Hoy". */
  count: "min-w-5 h-5 px-1.5 justify-center rounded-full text-xs",
  /** Etiqueta de alerta dentro de una StatCard. */
  alert: "px-2 py-0.5 rounded-md text-[13px]",
};

export function Badge({ children, variant = "alert", label }: { children: ReactNode; variant?: BadgeVariant; label?: string }) {
  return (
    <span aria-label={label} className={`inline-flex items-center font-semibold text-alert bg-alert-bg ${variants[variant]}`}>
      {children}
    </span>
  );
}

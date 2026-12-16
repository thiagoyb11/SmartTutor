import type { EstadoSubtema } from "../../api";

/** Estado de un subtema (HU-08). */
// Solo el ícono, en su color y con un resplandor suave del mismo tono (decisión del Estudiante).
const estilos: Record<EstadoSubtema, { color: string; brillo: string; etiqueta: string }> = {
  Aprobado: { color: "text-emerald-600", brillo: "drop-shadow-[0_0_3px_rgb(5_150_105/0.55)]", etiqueta: "Aprobado" },
  ConDeuda: { color: "text-red-600", brillo: "drop-shadow-[0_0_3px_rgb(220_38_38/0.5)]", etiqueta: "Con deuda" },
  EnCurso: { color: "text-blue-600", brillo: "drop-shadow-[0_0_3px_rgb(37_99_235/0.5)]", etiqueta: "En curso" },
  Pendiente: { color: "text-blue-600", brillo: "drop-shadow-[0_0_3px_rgb(37_99_235/0.45)]", etiqueta: "Pendiente" },
};

export function EstadoIcono({ estado, size = 15 }: { estado: EstadoSubtema; size?: number }) {
  const e = estilos[estado];
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2.6}
      strokeLinecap="round" strokeLinejoin="round" role="img" aria-label={e.etiqueta}
      className={`shrink-0 ${e.color} ${e.brillo}`}>
      {estado === "Aprobado" && <path d="M5 12.5l4.5 4.5L19 7.5" />}
      {estado === "ConDeuda" && <path d="M7 7l10 10M17 7L7 17" />}
      {estado === "EnCurso" && <g fill="currentColor" stroke="none"><circle cx="5.5" cy="12" r="2" /><circle cx="12" cy="12" r="2" /><circle cx="18.5" cy="12" r="2" /></g>}
      {estado === "Pendiente" && <path d="M7 12h10" />}
    </svg>
  );
}

export function etiquetaEstado(estado: EstadoSubtema) {
  return estilos[estado].etiqueta;
}

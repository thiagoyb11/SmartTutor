const meses = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];

/** `125` → `2 h 05 min`; `40` → `40 min`. */
export function duracion(min: number): string {
  const h = Math.floor(min / 60);
  const m = min % 60;
  return h === 0 ? `${m} min` : `${h} h ${String(m).padStart(2, "0")} min`;
}

/** `265` → `4 h 25`; `40` → `40 min` (para números grandes). */
export function duracionCorta(min: number): string {
  const h = Math.floor(min / 60);
  return h === 0 ? `${min} min` : `${h} h ${String(min % 60).padStart(2, "0")}`;
}

/** `2027-03-15` → `15 mar`. */
export function fechaCorta(fecha: string): string {
  const [, m, d] = fecha.split("-").map(Number);
  return `${d} ${meses[m - 1]}`;
}

/** Días enteros desde hoy hasta la fecha (`AAAA-MM-DD`). */
export function diasHasta(fecha: string): number {
  const [a, m, d] = fecha.split("-").map(Number);
  const hoy = new Date();
  const inicio = Date.UTC(hoy.getFullYear(), hoy.getMonth(), hoy.getDate());
  return Math.round((Date.UTC(a, m - 1, d) - inicio) / 86_400_000);
}

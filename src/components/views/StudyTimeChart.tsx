import { useState } from "react";
import { duracion, fechaCorta } from "../unidades/formato";
import { SegmentedControl } from "../ui/SegmentedControl";

/** Minutos de una sesión de estudio, por actividad. */
export interface Sesion {
  /** `AAAA-MM-DD`. */
  fecha: string;
  lectura: number;
  quiz: number;
  repaso: number;
}

type Rango = "7d" | "2w" | "1m" | "all";
const diasDelRango: Record<Exclude<Rango, "all">, number> = { "7d": 7, "2w": 14, "1m": 30 };

const series = [
  { clave: "repaso", label: "Repasos", color: "bg-chart-pink" },
  { clave: "quiz", label: "Cuestionarios", color: "bg-chart-yellow" },
  { clave: "lectura", label: "Lectura", color: "bg-chart-blue" },
] as const;

const aFecha = (d: Date) => d.toLocaleDateString("sv-SE"); // AAAA-MM-DD local

/** Los días desde `desde` hasta hoy, inclusive. */
function diasHastaHoy(desde: string): string[] {
  const dias: string[] = [];
  const d = new Date(desde + "T12:00");
  const hoy = aFecha(new Date());
  while (aFecha(d) <= hoy) { dias.push(aFecha(d)); d.setDate(d.getDate() + 1); }
  return dias;
}

/** Barras apiladas por día: minutos de lectura, cuestionarios y repasos (CU-17). */
export function StudyTimeChart({ sesiones }: { sesiones: Sesion[] }) {
  const [rango, setRango] = useState<Rango>("2w");

  const primera = sesiones.reduce((min, s) => (s.fecha < min ? s.fecha : min), aFecha(new Date()));
  const inicio = new Date();
  if (rango !== "all") inicio.setDate(inicio.getDate() - diasDelRango[rango] + 1);
  const dias = diasHastaHoy(rango === "all" ? primera : aFecha(inicio));

  const porDia = new Map(dias.map((d) => [d, { lectura: 0, quiz: 0, repaso: 0 }]));
  const enRango = sesiones.filter((s) => porDia.has(s.fecha));
  for (const s of enRango) {
    const d = porDia.get(s.fecha)!;
    d.lectura += s.lectura; d.quiz += s.quiz; d.repaso += s.repaso;
  }
  const total = (d: { lectura: number; quiz: number; repaso: number }) => d.lectura + d.quiz + d.repaso;
  const minutos = [...porDia.values()].reduce((t, d) => t + total(d), 0);
  // La escala crece de a 30 minutos, con 60 como mínimo.
  const tope = Math.max(60, Math.ceil(Math.max(0, ...[...porDia.values()].map(total)) / 30) * 30);

  return (
    <section className="rounded-card bg-surface px-6 py-5 shadow-card">
      <div className="flex flex-wrap items-baseline justify-between gap-3">
        <h2 className="text-[15px] font-semibold">Tiempo de estudio</h2>
        <span className="text-[13px] text-ink-muted">
          {enRango.length} {enRango.length === 1 ? "sesión" : "sesiones"} · {duracion(minutos)}
        </span>
      </div>
      <div className="mt-3 mb-4 flex flex-wrap items-center justify-between gap-3">
        <SegmentedControl label="Rango" value={rango} onChange={setRango}
          options={[{ value: "7d", label: "7D" }, { value: "2w", label: "2S" }, { value: "1m", label: "1M" }, { value: "all", label: "Todo" }]} />
        <div className="flex flex-wrap gap-[18px] text-[13px] text-ink-muted">
          {[...series].reverse().map((s) => (
            <span key={s.clave} className="flex items-center gap-1.5"><span className={`size-2 rounded-[2px] ${s.color}`} />{s.label}</span>
          ))}
        </div>
      </div>

      {minutos === 0 ? (
        <p className="flex h-[200px] items-center justify-center rounded-[10px] border border-dashed border-line text-[13.5px] text-ink-muted">
          Todavía no hay sesiones registradas en este período.
        </p>
      ) : (
        <>
          <div className="relative h-[200px] border-b border-line pl-[34px]">
            {[1, 0.5].map((f) => (
              <div key={f} className="absolute right-0 left-[34px] border-t border-line" style={{ top: `${(1 - f) * 100}%` }}>
                <span className="absolute -top-2 -left-[34px] text-xs text-ink-faint">{Math.round(tope * f)}′</span>
              </div>
            ))}
            <div className="relative flex h-full items-end gap-[3px]">
              {dias.map((d) => {
                const v = porDia.get(d)!;
                return (
                  <div key={d} title={`${fechaCorta(d)} · ${total(v)} min`} className="flex h-full flex-1 flex-col justify-end">
                    {series.filter((s) => v[s.clave] > 0).map((s, i) => (
                      <div key={s.clave} className={`mx-auto w-full max-w-7 ${s.color} ${i === 0 ? "rounded-t" : ""}`} style={{ height: `${(v[s.clave] / tope) * 100}%` }} />
                    ))}
                  </div>
                );
              })}
            </div>
          </div>
          <div className="mt-2 flex justify-between pl-[34px] text-xs text-ink-faint">
            <span>{fechaCorta(dias[0])}</span>
            {dias.length > 2 && <span>{fechaCorta(dias[Math.floor(dias.length / 2)])}</span>}
            <span>{fechaCorta(dias[dias.length - 1])}</span>
          </div>
        </>
      )}
    </section>
  );
}

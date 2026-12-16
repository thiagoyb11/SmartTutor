import { useEffect, useState } from "react";
import { leerLectura, type Subtema, type Tema, type Unidad } from "../../api";
import { EstadoIcono, etiquetaEstado } from "./EstadoIcono";
import { Markdown } from "./Markdown";

/** Una lectura (HU-08, CU-16): el texto renderizado y, aparte, los datos del subtema. */
export function LecturaView({ unidad, tema, subtema }: { unidad: Unidad; tema: Tema; subtema: Subtema }) {
  const [texto, setTexto] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setTexto(null);
    setError(null);
    leerLectura(unidad.id, subtema.id).then((r) => {
      if (r.status === "ok") setTexto(r.data);
      else setError(r.error.tipo === "PlanInvalido" ? r.error.detalle.mensaje : r.error.tipo === "Io" ? r.error.detalle : "La lectura no está disponible.");
    });
  }, [unidad.id, subtema.id]);

  const r = subtema.resultado;
  const datos: [string, string | null | undefined][] = [
    ["Pretest", r?.pretest],
    ["Quiz", r?.quiz],
    ["Inicio", subtema.inicio],
    ["Cerrado", r?.fecha],
    ["Tiempo", r ? (r.tiempo ? `${r.tiempo.minutos} min (est. ${r.tiempo.estimado})` : "no medido") : null],
    ["En pausa", subtema.pausado_min ? `${subtema.pausado_min} min` : null],
  ];

  return (
    // Con poco ancho (container query), el estado y la fuente pasan arriba del texto.
    <div className="@container">
    <div className="mx-auto flex max-w-[1020px] flex-col-reverse gap-6 @[760px]:flex-row @[760px]:items-start @[760px]:gap-10">
      <article className="min-w-0 flex-1">
        <p className="mb-4 text-[13px] text-ink-muted">{tema.id} · {tema.titulo} · ~{subtema.minutos} min</p>
        {error && <p role="alert" className="text-[13.5px] text-alert">No se pudo abrir la lectura: {error}</p>}
        {texto != null && <Markdown>{texto}</Markdown>}
      </article>

      <aside className="flex flex-wrap gap-3 @[760px]:sticky @[760px]:top-0 @[760px]:w-[230px] @[760px]:shrink-0 @[760px]:flex-col">
        <div className="min-w-[220px] flex-1 rounded-card bg-surface px-4 py-4 shadow-card @[760px]:flex-none">
          <div className="flex items-center gap-2 text-[14px] font-semibold">
            <EstadoIcono estado={subtema.estado} size={16} /> {etiquetaEstado(subtema.estado)}
          </div>
          <dl className="mt-3 flex flex-col gap-2 text-[13px]">
            {datos.filter(([, v]) => v).map(([k, v]) => (
              <div key={k} className="flex justify-between gap-3">
                <dt className="text-ink-muted">{k}</dt>
                <dd className="text-right font-medium tabular-nums">{v}</dd>
              </div>
            ))}
          </dl>
        </div>
        <div className="min-w-[220px] flex-1 rounded-card bg-surface px-4 py-4 text-[13px] shadow-card @[760px]:flex-none">
          <div className="text-ink-muted">Fuente</div>
          <div className="mt-1.5 break-words text-ink-soft">{subtema.fuente.replace(/`/g, "")}</div>
        </div>
      </aside>
    </div>
    </div>
  );
}

import { useEffect, useState, type ReactNode } from "react";
import { leerLectura, type Subtema, type Tema, type Unidad } from "../../api";
import { Icon, type IconName } from "../ui/Icon";
import { EstadoIcono, etiquetaEstado } from "./EstadoIcono";
import { Markdown } from "./Markdown";

/** Separa el primer `# Título` del resto, para poner las propiedades entre los dos. */
function separarTitulo(texto: string): [string | null, string] {
  const m = texto.match(/^\s*(# [^\n]+)\n?/);
  return m ? [m[1], texto.slice(m[0].length)] : [null, texto];
}

// Lecturas ya leídas, por unidad y subtema: son livianas y al volver a una no se lee el archivo de nuevo.
const leidas = new Map<string, string>();

/** Una lectura (HU-08, CU-16): el título, las propiedades del subtema en una tarjeta y el texto. */
export function LecturaView({ unidad, tema, subtema }: { unidad: Unidad; tema: Tema; subtema: Subtema }) {
  const clave = `${unidad.id}/${subtema.id}`;
  const [texto, setTexto] = useState(() => leidas.get(clave) ?? null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setError(null);
    const guardada = leidas.get(clave);
    setTexto(guardada ?? null);
    if (guardada != null) return;
    leerLectura(unidad.id, subtema.id).then((r) => {
      if (r.status === "ok") {
        leidas.set(clave, r.data);
        setTexto(r.data);
      } else setError(r.error.tipo === "PlanInvalido" ? r.error.detalle.mensaje : r.error.tipo === "Io" ? r.error.detalle : "La lectura no está disponible.");
    });
  }, [clave, unidad.id, subtema.id]);

  const r = subtema.resultado;
  const propiedades: [IconName, string, ReactNode][] = [
    ["estado", "Estado", <span className="flex items-center gap-1.5"><EstadoIcono estado={subtema.estado} size={14} />{etiquetaEstado(subtema.estado)}</span>],
    ["etiqueta", "Tema", `${tema.id} · ${tema.titulo}`],
    ["reloj", "Estimado", `~${subtema.minutos} min`],
    ["pregunta", "Pretest", r?.pretest],
    ["lista", "Quiz", r?.quiz],
    ["inicio", "Inicio", subtema.inicio],
    ["bandera", "Cerrado", r?.fecha],
    ["cronometro", "Tiempo", r ? (r.tiempo ? `${r.tiempo.minutos} min (est. ${r.tiempo.estimado})` : "no medido") : null],
    ["pausa", "En pausa", subtema.pausado_min ? `${subtema.pausado_min} min` : null],
  ];
  const [titulo, cuerpo] = texto != null ? separarTitulo(texto) : [null, ""];

  return (
    <article className="mx-auto max-w-[760px]">
      {error && <p role="alert" className="text-[13.5px] text-alert">No se pudo abrir la lectura: {error}</p>}
      {texto != null && (
        <>
          {titulo && <Markdown>{titulo}</Markdown>}
          {/* Las propiedades en una sola tarjeta, en grilla para aprovechar el ancho. */}
          <dl className="my-6 grid grid-cols-[repeat(auto-fill,minmax(170px,1fr))] gap-x-6 gap-y-4 rounded-card bg-surface px-5 py-4 shadow-card">
            {propiedades.filter(([, , v]) => v).map(([icono, nombre, valor]) => (
              <Propiedad key={nombre} icono={icono} nombre={nombre}>{valor}</Propiedad>
            ))}
            <Propiedad icono="libro" nombre="Fuente" ancha>{subtema.fuente.replace(/`/g, "")}</Propiedad>
          </dl>
          <Markdown>{cuerpo}</Markdown>
        </>
      )}
    </article>
  );
}

function Propiedad({ icono, nombre, ancha, children }: { icono: IconName; nombre: string; ancha?: boolean; children: ReactNode }) {
  return (
    <div className={`min-w-0 ${ancha ? "col-span-full" : ""}`}>
      <dt className="flex items-center gap-1.5 text-[12.5px] text-ink-muted"><Icon name={icono} size={14} />{nombre}</dt>
      <dd className="mt-1 text-[13.5px] font-medium break-words text-ink tabular-nums">{children}</dd>
    </div>
  );
}

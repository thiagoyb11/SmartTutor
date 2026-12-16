import { mermaid } from "@streamdown/mermaid";
import { useEffect, useId, useState } from "react";
import type { CustomRendererProps } from "streamdown";

// Diagramas ya dibujados, por código: al volver a una lectura aparecen al instante.
const dibujados = new Map<string, string>();

/**
 * Un bloque `mermaid` de una lectura. Se dibuja apenas se abre la lectura, y no al
 * acercarse con el scroll como en Streamdown, para que bajar rápido no dé un tirón.
 */
export function DiagramaMermaid({ code }: CustomRendererProps) {
  const id = `diagrama-${useId().replace(/:/g, "")}`;
  const [svg, setSvg] = useState(() => dibujados.get(code) ?? null);
  const [error, setError] = useState(false);

  useEffect(() => {
    if (dibujados.has(code)) return;
    let vigente = true;
    mermaid.getMermaid().render(id, code)
      .then(({ svg }) => {
        dibujados.set(code, svg);
        if (vigente) setSvg(svg);
      })
      .catch(() => vigente && setError(true));
    return () => { vigente = false; };
  }, [id, code]);

  if (error) {
    return (
      <div className="my-4">
        <p className="mb-1.5 text-[12.5px] text-alert">No se pudo dibujar este diagrama.</p>
        <pre className="overflow-x-auto rounded-md border border-line bg-surface p-3 text-[13px]">{code}</pre>
      </div>
    );
  }
  if (!svg) return <div aria-label="Dibujando diagrama" className="my-4 h-56 animate-pulse rounded-md bg-black/[0.05]" />;
  // El SVG lo genera Mermaid con securityLevel "strict" (el valor por defecto), que limpia el código.
  return <div className="my-4 flex justify-center [&_svg]:max-w-full" dangerouslySetInnerHTML={{ __html: svg }} />;
}

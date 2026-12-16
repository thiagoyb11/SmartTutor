import { Streamdown, defaultRehypePlugins, defaultRemarkPlugins } from "streamdown";
import { code } from "@streamdown/code";
import { createMathPlugin } from "@streamdown/math";
import remarkCallouts from "@portaljs/remark-callouts";
import remarkMarkers from "remark-flexible-markers";
import "katex/contrib/mhchem"; // química: \ce{H2O}, reacciones (lo registra en el KaTeX de @streamdown/math)
import "katex/dist/katex.min.css";
import "streamdown/styles.css";
import { DiagramaMermaid } from "./DiagramaMermaid";

// Render de las lecturas (HU-08): Streamdown trae Markdown con GFM, LaTeX (KaTeX),
// Mermaid y código con colores (Shiki). Se le suman, como en Obsidian, los callouts
// (`> [!warning] Título`) y el resaltado (`==texto==`).

const math = createMathPlugin({ singleDollarTextMath: true }); // `$x$` en línea, como en Obsidian
// Los diagramas los dibuja DiagramaMermaid (al abrir la lectura), no el plugin de Streamdown.
const plugins = { code, math, renderers: [{ language: "mermaid", component: DiagramaMermaid }] };

const remarkPlugins = [...Object.values(defaultRemarkPlugins), remarkCallouts, remarkMarkers];

// El filtro de seguridad de Streamdown, con lo mínimo para que pasen los callouts
// (clases e íconos SVG) y el resaltado. Los scripts y los atributos `on…` se siguen sacando.
const [sanitize, base] = defaultRehypePlugins.sanitize as [unknown, { tagNames?: string[]; attributes?: Record<string, unknown[]> }];
const conClase = (tag: string) => [...(base.attributes?.[tag] ?? []), "className"];
const schema = {
  ...base,
  tagNames: [...(base.tagNames ?? []), "mark", "svg", "path", "line", "circle", "polyline", "polygon", "rect"],
  attributes: {
    ...base.attributes,
    div: conClase("div"),
    blockquote: conClase("blockquote"),
    span: conClase("span"),
    mark: ["className"],
    svg: ["viewBox", "width", "height", "fill", "stroke", "strokeWidth", "strokeLinecap", "strokeLinejoin", "className"],
    path: ["d"],
    line: ["x1", "y1", "x2", "y2"],
    circle: ["cx", "cy", "r"],
    polyline: ["points"],
    polygon: ["points"],
    rect: ["x", "y", "width", "height", "rx", "ry"],
  },
};
const rehypePlugins = Object.entries(defaultRehypePlugins).map(([nombre, p]) => (nombre === "sanitize" ? [sanitize, schema] : p)) as never[];

export function Markdown({ children }: { children: string }) {
  return (
    <Streamdown mode="static" controls={false} plugins={plugins} remarkPlugins={remarkPlugins} rehypePlugins={rehypePlugins}
      className="lectura text-base leading-[1.65] text-ink-soft">
      {children}
    </Streamdown>
  );
}

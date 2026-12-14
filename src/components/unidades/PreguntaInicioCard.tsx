import { useEffect, useState } from "react";
import type { PreguntaInicio } from "../../api";

const OTRA = "Otra";
const SEPARADOR = "; ";

/** Pregunta de la inicialización: fecha, opciones (con "Otra") o texto. */
export function PreguntaInicioCard({ pregunta, valor, onCambio }: {
  pregunta: PreguntaInicio;
  valor: string;
  onCambio: (valor: string) => void;
}) {
  const campo = "h-10 w-full rounded-[10px] border border-line bg-surface px-3.5 text-[15px] outline-none focus:border-[#2563EB]";
  return (
    <div>
      <p className="mb-[18px] text-lg leading-snug font-semibold">{pregunta.texto}</p>
      {pregunta.tipo === "fecha" && (
        <input type="date" autoFocus className={campo} value={valor} onChange={(e) => onCambio(e.target.value)} />
      )}
      {pregunta.tipo === "texto" && (
        <textarea autoFocus rows={3} className={`${campo} h-auto py-2.5`} value={valor} onChange={(e) => onCambio(e.target.value)} />
      )}
      {pregunta.tipo === "opcion" && <Opciones pregunta={pregunta} onCambio={onCambio} />}
    </div>
  );
}

function Opciones({ pregunta, onCambio }: { pregunta: PreguntaInicio; onCambio: (valor: string) => void }) {
  const [elegidas, setElegidas] = useState<string[]>([]);
  const [otra, setOtra] = useState("");
  const opciones = [...(pregunta.opciones ?? []), OTRA];

  // La respuesta que se manda: las opciones elegidas, con el texto de "Otra".
  useEffect(() => {
    onCambio(elegidas.map((o) => (o === OTRA ? otra.trim() : o)).filter(Boolean).join(SEPARADOR));
  }, [elegidas, otra]);

  function elegir(o: string) {
    if (!pregunta.multiple) return setElegidas([o]);
    setElegidas((prev) => (prev.includes(o) ? prev.filter((e) => e !== o) : [...prev, o]));
  }

  return (
    <div role={pregunta.multiple ? "group" : "radiogroup"} aria-label="Opciones" className="flex flex-col gap-2.5">
      {opciones.map((o, i) => {
        const on = elegidas.includes(o);
        return (
          <button key={o} role={pregunta.multiple ? "checkbox" : "radio"} aria-checked={on} onClick={() => elegir(o)}
            className={`flex w-full items-center gap-3 rounded-xl px-3.5 py-3 text-left text-[15px] text-ink ${on
              ? "bg-select outline-[1.5px] outline-chart-blue -outline-offset-[1.5px]"
              : "border border-line bg-surface hover:bg-canvas"}`}>
            <span className={`flex size-[26px] shrink-0 items-center justify-center rounded-lg text-[13px] font-semibold ${on ? "bg-chart-blue text-white" : "bg-control text-ink-muted"}`}>
              {String.fromCharCode(65 + i)}
            </span>
            <span>{o}</span>
          </button>
        );
      })}
      {elegidas.includes(OTRA) && (
        <input autoFocus placeholder="Escribí tu respuesta" value={otra} onChange={(e) => setOtra(e.target.value)}
          className="h-10 rounded-[10px] border border-line bg-surface px-3.5 text-[15px] outline-none focus:border-[#2563EB]" />
      )}
      {pregunta.multiple && <p className="text-[12.5px] text-ink-faint">Podés elegir más de una.</p>}
    </div>
  );
}

// Contenido estático de ejemplo. El render real de Markdown (tablas, código, LaTeX, Mermaid) es una decisión pendiente.
export function ReadingView({ onFinish }: { onFinish: () => void }) {
  return (
    <article className="mx-auto max-w-[720px] text-base leading-[1.65]">
      <h1 className="text-[28px] font-bold">1.2 Planificación de procesos</h1>
      <p className="mt-1.5 mb-5 text-[13px] text-ink-muted">Tema 1 · Procesos · ~12 min · Fuente: teoria/02-planificacion.pdf p. 3–8</p>
      <div className="rounded-[14px] bg-surface px-[18px] py-3.5 text-sm shadow-card">
        <b className="font-semibold">Mientras leés, buscá:</b>
        <ul className="mt-1.5 list-disc pl-[18px] text-ink-soft">
          <li>Qué criterio usa SJF para elegir el próximo proceso.</li>
          <li>Qué pasa cuando se agota el quantum en Round Robin.</li>
          <li>Por qué FCFS puede producir el efecto convoy.</li>
        </ul>
      </div>
      <h2 className="mt-7 mb-2 text-xl font-semibold">El planificador de corto plazo</h2>
      <p className="text-ink-soft">
        Cuando la CPU queda libre, el planificador elige qué proceso de la cola de listos se ejecuta a continuación. El criterio que use
        define el tiempo de espera promedio, el tiempo de respuesta y la utilización de la CPU.
      </p>
      <h2 className="mt-6 mb-2 text-xl font-semibold">FCFS vs SJF vs Round Robin</h2>
      <div className="overflow-x-auto rounded-xl bg-surface">
        <table className="w-full border-collapse text-sm">
          <thead>
            <tr className="bg-control text-left">
              <th className="px-3 py-2.5 font-semibold" />
              <th className="px-3 py-2.5 font-semibold">FCFS</th>
              <th className="px-3 py-2.5 font-semibold">SJF</th>
              <th className="px-3 py-2.5 font-semibold">Round Robin</th>
            </tr>
          </thead>
          <tbody className="[&_td]:border-t [&_td]:border-line [&_td]:px-3 [&_td]:py-2.5">
            <tr><td>Criterio</td><td>Orden de llegada</td><td>Ráfaga más corta</td><td>Turnos de un quantum</td></tr>
            <tr><td>Apropiativo</td><td>No</td><td>No (SRTF sí)</td><td>Sí</td></tr>
          </tbody>
        </table>
      </div>
      <div className="mt-7 flex items-center justify-between text-[13px] text-ink-muted">
        <span>Sección 2 de 4</span>
        <button onClick={onFinish} className="h-[38px] rounded-[10px] bg-ink px-4 text-sm font-semibold text-white hover:bg-ink-soft">
          Terminé de leer
        </button>
      </div>
    </article>
  );
}

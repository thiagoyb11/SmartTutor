import { useEffect, useState } from "react";
import { listarUnidades, prepararEntorno, type EstadoAgentes, type Unidad } from "./api";
import { ConfiguracionView } from "./components/agente/ConfiguracionView";
import { PantallaCarga } from "./components/agente/PantallaCarga";
import { ModalConectarProveedor, RequiereAgente } from "./components/agente/RequiereAgente";
import { ChatPanel } from "./components/chat/ChatPanel";
import { QuizView } from "./components/quiz/QuizView";
import { Sidebar } from "./components/sidebar/Sidebar";
import { TopBar } from "./components/topbar/TopBar";
import { AgregarUnidadModal } from "./components/unidades/AgregarUnidadModal";
import { ResumenSinPlan } from "./components/unidades/ResumenSinPlan";
import { SinUnidades } from "./components/unidades/SinUnidades";
import { CalendarView } from "./components/views/CalendarView";
import { ReadingView } from "./components/views/ReadingView";
import { SummaryView } from "./components/views/SummaryView";
import {
  calendarEntries, calendarMonth, chatMessages, currentQuestion, dailyReviews,
  pendingReviewsToday, progress, stats, studyDays,
} from "./mocks/studyData";
import type { ViewId } from "./types";

export default function App() {
  const [view, setView] = useState<ViewId>("summary");
  const [agentes, setAgentes] = useState<EstadoAgentes | null>(null);
  const [unidades, setUnidades] = useState<Unidad[]>([]);
  const [unidadActiva, setUnidadActiva] = useState<string | null>(null);
  const [agregando, setAgregando] = useState(false);
  const [errorInicio, setErrorInicio] = useState<string | null>(null);

  // Pantalla de carga: el backend verifica el agente (HU-01) y lee las unidades de estudio (HU-05).
  useEffect(() => {
    const minimo = new Promise((r) => setTimeout(r, 1200)); // que la animación llegue a verse
    Promise.all([prepararEntorno(), listarUnidades(), minimo]).then(([a, u]) => {
      if (a.status === "error") return setErrorInicio(a.error.tipo === "Io" ? a.error.detalle : a.error.tipo);
      if (u.status === "error") return setErrorInicio(u.error.tipo === "Io" ? u.error.detalle : u.error.tipo);
      setAgentes(a.data);
      setUnidades(u.data);
      setUnidadActiva(u.data[0]?.id ?? null);
    });
  }, []);

  if (errorInicio) return <div className="flex h-full items-center justify-center p-8 text-center text-alert">No se pudo preparar el entorno: {errorInicio}</div>;
  if (!agentes) return <PantallaCarga />;

  const conectado = agentes.conectado != null;
  const irAConfiguracion = () => { setAgregando(false); setView("settings"); };
  const abrirUnidad = (id: string) => { setUnidadActiva(id); setView("summary"); };

  const unidad = unidades.find((u) => u.id === unidadActiva) ?? null;
  // El chat pertenece a una unidad de estudio (su conversación); fuera de una unidad no se muestra.
  const enUnidad = unidad != null && (view === "summary" || view === "reading" || view === "quiz");
  const crumbs = view === "settings" ? ["Configuración"]
    : view === "calendar" ? ["Calendario"]
    : unidad ? [unidad.nombre, { summary: "Resumen", reading: "Lectura", quiz: "Quiz" }[view]]
    : ["Inicio"];

  return (
    <div className="flex h-full">
      <Sidebar unidades={unidades} unidadActiva={unidadActiva} view={view} pendingReviews={pendingReviewsToday}
        locked={view === "quiz"} onNavigate={setView} onOpenUnidad={abrirUnidad}
        onAgregarUnidad={() => setAgregando(true)} onOpenSettings={irAConfiguracion} />

      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar crumbs={crumbs} progress={unidad?.tiene_plan ? progress : null} reviews={unidad?.tiene_plan ? dailyReviews : null} />
        <div className="flex min-h-0 flex-1">
          <main className="min-w-0 flex-1 overflow-y-auto px-9 pt-8 pb-10">
            {view === "summary" && !unidad && <SinUnidades onAgregar={() => setAgregando(true)} />}
            {view === "summary" && unidad && (unidad.tiene_plan
              ? <SummaryView stats={stats} days={studyDays} />
              : <ResumenSinPlan unidad={unidad} />)}
            {view === "reading" && <ReadingView onFinish={() => setView("quiz")} />}
            {view === "quiz" && (
              <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="min-h-full">
                <QuizView question={currentQuestion} elapsedLabel="0:42" onAnswer={() => setView("summary")} />
              </RequiereAgente>
            )}
            {view === "calendar" && <CalendarView {...calendarMonth} entries={calendarEntries} />}
            {view === "settings" && <ConfiguracionView estado={agentes} onCambio={setAgentes} />}
          </main>
          {enUnidad && (
            <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="flex shrink-0">
              <ChatPanel key={unidad.id} initialMessages={unidad.tiene_plan ? chatMessages : []} quizActive={view === "quiz"} />
            </RequiereAgente>
          )}
        </div>
      </div>

      {agregando && (conectado
        ? <AgregarUnidadModal nombresUsados={unidades.map((u) => u.nombre)} onCerrar={() => setAgregando(false)}
            onCreada={(nueva) => {
              setUnidades([...unidades, nueva].sort((a, b) => a.nombre.localeCompare(b.nombre, "es", { sensitivity: "base" })));
              setAgregando(false);
              abrirUnidad(nueva.id);
            }} />
        : <ModalConectarProveedor onIrAConfiguracion={irAConfiguracion} onCerrar={() => setAgregando(false)} />)}
    </div>
  );
}

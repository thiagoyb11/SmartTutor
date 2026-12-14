import { useEffect, useState } from "react";
import { prepararEntorno, type EstadoAgentes } from "./api";
import { ConfiguracionView } from "./components/agente/ConfiguracionView";
import { PantallaCarga } from "./components/agente/PantallaCarga";
import { RequiereAgente } from "./components/agente/RequiereAgente";
import { ChatPanel } from "./components/chat/ChatPanel";
import { QuizView } from "./components/quiz/QuizView";
import { Sidebar } from "./components/sidebar/Sidebar";
import { TopBar } from "./components/topbar/TopBar";
import { CalendarView } from "./components/views/CalendarView";
import { ReadingView } from "./components/views/ReadingView";
import { SummaryView } from "./components/views/SummaryView";
import {
  calendarEntries, calendarMonth, chatMessages, currentQuestion, dailyReviews,
  materias, pendingReviewsToday, progress, stats, studyDays,
} from "./mocks/studyData";
import type { ViewId } from "./types";

export default function App() {
  const [view, setView] = useState<ViewId>("summary");
  const [activeLectura, setActiveLectura] = useState<string | null>("1.2");
  const [agentes, setAgentes] = useState<EstadoAgentes | null>(null);
  const [errorInicio, setErrorInicio] = useState<string | null>(null);

  // Pantalla de carga: el backend carga la configuración y verifica el agente (HU-01).
  useEffect(() => {
    const minimo = new Promise((r) => setTimeout(r, 1200)); // que la animación llegue a verse
    Promise.all([prepararEntorno(), minimo]).then(([r]) => {
      if (r.status === "ok") setAgentes(r.data);
      else setErrorInicio(r.error.tipo === "Io" ? r.error.detalle : r.error.tipo);
    });
  }, []);

  if (errorInicio) return <div className="flex h-full items-center justify-center p-8 text-center text-alert">No se pudo preparar el entorno: {errorInicio}</div>;
  if (!agentes) return <PantallaCarga />;

  const conectado = agentes.conectado != null;
  const irAConfiguracion = () => setView("settings");

  const materia = materias[0];
  // El chat pertenece a una materia (su conversación con --resume); fuera de una materia no se muestra.
  const inMateria = view !== "calendar" && view !== "settings";
  const lectura = materia.lecturas.find((l) => l.id === activeLectura);
  const crumbs = view === "settings" ? ["Configuración"] : [materia.name, {
    summary: "Resumen",
    reading: lectura ? `${lectura.id} ${lectura.title}` : "Lectura",
    quiz: lectura ? `${lectura.id} · Quiz` : "Quiz",
    calendar: "Calendario",
  }[view]];

  return (
    <div className="flex h-full">
      <Sidebar materias={materias} view={view} activeLectura={activeLectura} pendingReviews={pendingReviewsToday}
        locked={view === "quiz"} onNavigate={setView}
        onOpenLectura={(id) => { setActiveLectura(id); setView("reading"); }} onOpenSettings={irAConfiguracion} />

      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar crumbs={crumbs} progress={progress} reviews={dailyReviews} />
        <div className="flex min-h-0 flex-1">
          <main className="min-w-0 flex-1 overflow-y-auto px-9 pt-8 pb-10">
            {view === "summary" && <SummaryView stats={stats} days={studyDays} />}
            {view === "reading" && <ReadingView onFinish={() => setView("quiz")} />}
            {view === "quiz" && (
              <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="min-h-full">
                <QuizView question={currentQuestion} elapsedLabel="0:42" onAnswer={() => setView("summary")} />
              </RequiereAgente>
            )}
            {view === "calendar" && <CalendarView {...calendarMonth} entries={calendarEntries} />}
            {view === "settings" && <ConfiguracionView estado={agentes} onCambio={setAgentes} />}
          </main>
          {inMateria && (
            <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="flex shrink-0">
              <ChatPanel key={materia.name} initialMessages={chatMessages} quizActive={view === "quiz"} />
            </RequiereAgente>
          )}
        </div>
      </div>
    </div>
  );
}

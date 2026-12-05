import { useState } from "react";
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

  const materia = materias[0];
  // El chat pertenece a una materia (su conversación con --resume); fuera de una materia no se muestra.
  const inMateria = view !== "calendar";
  const lectura = materia.lecturas.find((l) => l.id === activeLectura);
  const crumbs = [materia.name, {
    summary: "Resumen",
    reading: lectura ? `${lectura.id} ${lectura.title}` : "Lectura",
    quiz: lectura ? `${lectura.id} · Quiz` : "Quiz",
    calendar: "Calendario",
  }[view]];

  return (
    <div className="flex h-full">
      <Sidebar materias={materias} view={view} activeLectura={activeLectura} pendingReviews={pendingReviewsToday}
        locked={view === "quiz"} onNavigate={setView}
        onOpenLectura={(id) => { setActiveLectura(id); setView("reading"); }} />

      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar crumbs={crumbs} progress={progress} reviews={dailyReviews} />
        <div className="flex min-h-0 flex-1">
          <main className="min-w-0 flex-1 overflow-y-auto px-9 pt-8 pb-10">
            {view === "summary" && <SummaryView stats={stats} days={studyDays} />}
            {view === "reading" && <ReadingView onFinish={() => setView("quiz")} />}
            {view === "quiz" && <QuizView question={currentQuestion} elapsedLabel="0:42" onAnswer={() => setView("summary")} />}
            {view === "calendar" && <CalendarView {...calendarMonth} entries={calendarEntries} />}
          </main>
          {inMateria && <ChatPanel key={materia.name} initialMessages={chatMessages} quizActive={view === "quiz"} />}
        </div>
      </div>
    </div>
  );
}

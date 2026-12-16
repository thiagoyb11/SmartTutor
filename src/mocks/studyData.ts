// Datos de ejemplo para el shell de UI. Se reemplazan por llamadas a src/api/ cuando exista el backend.
import type {
  CalendarEntry, ChatMessageData, DailyReviews, Materia, QuizQuestionData,
  StudyProgress,
} from "../types";

export const materias: Materia[] = [
  {
    name: "Sistemas Operativos",
    lecturas: [
      { id: "1.1", title: "Procesos y estados", status: "done" },
      { id: "1.2", title: "Planificación de procesos", status: "inProgress" },
      { id: "1.3", title: "Hilos", status: "pending" },
      { id: "2.1", title: "Memoria virtual", status: "debt" },
      { id: "2.2", title: "Paginación", status: "pending" },
    ],
  },
  { name: "Probabilidad", lecturas: [] },
];

export const progress: StudyProgress = {
  pct: 32,
  doneLabel: "2 h 05 min de 6 h 30 min",
  remainingLabel: "~4 h 25 min",
  paceFactor: "1,82",
};

export const dailyReviews: DailyReviews = { done: 4, total: 6 };
export const pendingReviewsToday = dailyReviews.total - dailyReviews.done;

export const currentQuestion: QuizQuestionData = {
  index: 3,
  total: 5,
  subtopic: "1.2 Planificación de procesos",
  prompt: "Con Round Robin y un quantum de 4 ms, ¿qué pasa con un proceso que necesita 10 ms de CPU?",
  options: [
    { key: "A", text: "Se ejecuta los 10 ms sin interrupción" },
    { key: "B", text: "Corre 4 ms, vuelve al final de la cola y repite hasta terminar" },
    { key: "C", text: "Corre 4 ms y se descarta el resto" },
    { key: "D", text: "Espera a que terminen todos los procesos cortos" },
  ],
};

export const chatMessages: ChatMessageData[] = [
  { role: "user", text: "¿Qué diferencia hay entre SJF y SRTF?" },
  {
    role: "assistant",
    text: "SRTF es la versión apropiativa de SJF: si llega un proceso con ráfaga más corta que lo que le queda al actual, lo desaloja. En tu material está en la p. 6. ¿Qué pasaría con un proceso largo si siguen llegando cortos?",
  },
];

export const calendarMonth = { title: "Diciembre 2026", firstWeekday: 1 /* lunes = 0 */, days: 31, today: 5 };
export const calendarEntries: CalendarEntry[] = [
  { day: 5, reviews: 3 }, { day: 6, reviews: 1 }, { day: 8, reviews: 2 },
  { day: 11, reviews: 4 }, { day: 14, reviews: 2 }, { day: 15, exam: "Examen SO" },
];

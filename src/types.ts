export type ViewId = "summary" | "reading" | "quiz" | "calendar" | "settings";

/** Estado de un subtema, igual que en plan.md de study-skills. */
export type SubtopicStatus = "done" | "inProgress" | "pending" | "debt";

export interface Lectura {
  id: string; // "1.2"
  title: string;
  status: SubtopicStatus;
}

export interface Materia {
  name: string;
  lecturas: Lectura[];
}

export interface StudyProgress {
  pct: number;
  doneLabel: string;
  remainingLabel: string;
  paceFactor: string;
}

export interface DailyReviews {
  done: number;
  total: number;
}

export interface StatCardData {
  label: string;
  value: string;
  caption: string;
  tone?: "default" | "alert";
}

export interface StudyDay {
  label: string;
  readingMin: number;
  quizMin: number;
  reviewMin: number;
}

export interface QuizOption {
  key: string;
  text: string;
}

export interface QuizQuestionData {
  index: number;
  total: number;
  subtopic: string;
  prompt: string;
  options: QuizOption[];
}

export interface ChatMessageData {
  role: "user" | "assistant";
  text: string;
}

export interface CalendarEntry {
  day: number;
  reviews?: number;
  exam?: string;
}

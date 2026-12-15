import { useState } from "react";
import { motion } from "motion/react";
import { aparecer } from "../ui/animacion";
import type { QuizQuestionData } from "../../types";
import { ConfidenceSelector } from "./ConfidenceSelector";
import { QuizQuestion } from "./QuizQuestion";

export function QuizView({ question, elapsedLabel, onAnswer }: {
  question: QuizQuestionData;
  elapsedLabel: string;
  onAnswer: (key: string, confidence: number) => void;
}) {
  const [selected, setSelected] = useState<string | null>(null);
  const [confidence, setConfidence] = useState<number | null>(null);
  const ready = selected !== null && confidence !== null;

  return (
    <section className="mx-auto max-w-[680px]">
      <div className="flex items-center justify-between text-[13px] text-ink-muted">
        <span>Quiz · {question.subtopic}</span>
        <span>Pregunta {question.index} de {question.total} · {elapsedLabel}</span>
      </div>
      <div aria-hidden="true" className="mt-2.5 mb-6 grid gap-1.5" style={{ gridTemplateColumns: `repeat(${question.total}, minmax(0, 1fr))` }}>
        {Array.from({ length: question.total }, (_, i) => (
          <span key={i} className={`h-1 rounded transition-colors duration-200 ${i + 1 < question.index ? "bg-chart-blue" : i + 1 === question.index ? "bg-ink" : "bg-track"}`} />
        ))}
      </div>
      <motion.div key={question.index} {...aparecer} className="rounded-panel bg-surface p-6 shadow-card">
        <QuizQuestion prompt={question.prompt} options={question.options} selected={selected} onSelect={setSelected} />
        <div className="mt-[22px]">
          <ConfidenceSelector value={confidence} onChange={setConfidence} />
        </div>
        <div className="mt-[22px] flex justify-end">
          <button disabled={!ready} onClick={() => ready && onAnswer(selected, confidence)}
            className="h-10 rounded-[10px] bg-ink px-[18px] text-sm font-semibold text-white disabled:cursor-not-allowed disabled:opacity-40">
            Responder
          </button>
        </div>
      </motion.div>
    </section>
  );
}

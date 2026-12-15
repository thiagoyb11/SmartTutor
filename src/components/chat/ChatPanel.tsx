import { motion } from "motion/react";
import { aparecer } from "../ui/animacion";
import { useState } from "react";
import type { ChatMessageData } from "../../types";
import { ChatInput } from "./ChatInput";
import { ChatMessage } from "./ChatMessage";

export function ChatPanel({ initialMessages, quizActive }: { initialMessages: ChatMessageData[]; quizActive: boolean }) {
  const [messages, setMessages] = useState(initialMessages);
  return (
    <aside className="flex w-[340px] shrink-0 flex-col border-l border-line bg-chat">
      <div className="border-b border-line px-5 py-4 text-[15px] font-semibold">Tutor</div>
      {quizActive && (
        <div className="mx-4 mt-3.5 rounded-[10px] bg-notice-bg px-3 py-2.5 text-[12.5px] text-notice-ink">
          Durante el quiz el tutor da pistas sin la respuesta. Si pedís una, esa pregunta cuenta con confianza 1.
        </div>
      )}
      <div className="flex flex-1 flex-col gap-3 overflow-y-auto p-4">
        {messages.map((m, i) => (
          <motion.div key={i} {...aparecer} className="flex flex-col"><ChatMessage {...m} /></motion.div>
        ))}
      </div>
      <div className="px-4 pt-3 pb-4">
        {/* Sin backend todavía: el mensaje solo se agrega localmente. */}
        <ChatInput onSend={(text) => setMessages([...messages, { role: "user", text }])} />
      </div>
    </aside>
  );
}

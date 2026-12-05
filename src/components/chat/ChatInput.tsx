import { useState } from "react";
import { Icon } from "../ui/Icon";

export function ChatInput({ onSend }: { onSend: (text: string) => void }) {
  const [text, setText] = useState("");
  function submit(e: React.FormEvent) {
    e.preventDefault();
    if (!text.trim()) return;
    onSend(text.trim());
    setText("");
  }
  return (
    <form onSubmit={submit} className="flex gap-2 rounded-xl border border-[#dadde3] bg-surface py-2 pr-2 pl-3">
      <label htmlFor="chat-input" className="sr-only">Mensaje al tutor</label>
      <input id="chat-input" value={text} onChange={(e) => setText(e.target.value)} placeholder="Preguntale al tutor…"
        className="flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-ink-faint" />
      <button type="submit" aria-label="Enviar" className="flex size-8 items-center justify-center rounded-lg bg-ink text-white">
        <Icon name="send" size={14} strokeWidth={2} />
      </button>
    </form>
  );
}

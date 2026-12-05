import type { ChatMessageData } from "../../types";

export function ChatMessage({ role, text }: ChatMessageData) {
  return role === "user" ? (
    <div className="max-w-[85%] self-end rounded-[14px_14px_4px_14px] bg-ink px-3 py-2.5 text-sm text-white">{text}</div>
  ) : (
    <div className="max-w-[90%] rounded-[14px_14px_14px_4px] border border-line bg-surface px-3 py-2.5 text-sm leading-relaxed text-ink-soft">{text}</div>
  );
}

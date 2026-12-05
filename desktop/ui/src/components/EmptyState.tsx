import type { ReactNode } from "react";

type Props = {
  icon?: ReactNode;
  title: string;
  hint?: string;
};

const defaultIcon = (
  <svg className="empty-state-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden>
    <path d="M4 6h16M4 12h16M4 18h10" />
  </svg>
);

export default function EmptyState({ icon, title, hint }: Props) {
  return (
    <div className="empty-state empty-state-dashed" role="status">
      {icon ?? defaultIcon}
      <p>{title}</p>
      {hint ? <p className="hint">{hint}</p> : null}
    </div>
  );
}

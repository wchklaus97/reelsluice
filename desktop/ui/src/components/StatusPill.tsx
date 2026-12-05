import type { ReactNode } from "react";

type Props = {
  running?: boolean;
  label: string;
  children?: ReactNode;
};

export default function StatusPill({ running, label, children }: Props) {
  return (
    <span className="status-pill" role="status">
      <span className={`status-dot ${running ? "running" : ""}`} aria-hidden />
      {label}
      {children}
    </span>
  );
}

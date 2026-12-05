import type { ReactNode } from "react";

type Props = {
  title?: string;
  children: ReactNode;
  id?: string;
  className?: string;
};

export default function Card({ title, children, id, className }: Props) {
  return (
    <section className={`card ${className ?? ""}`.trim()} id={id}>
      {title ? <h3>{title}</h3> : null}
      {children}
    </section>
  );
}

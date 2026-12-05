type Props = {
  title: string;
  lead?: string;
};

export default function PageHeader({ title, lead }: Props) {
  return (
    <header className="page-header">
      <h2>{title}</h2>
      {lead ? <p className="lead">{lead}</p> : null}
    </header>
  );
}

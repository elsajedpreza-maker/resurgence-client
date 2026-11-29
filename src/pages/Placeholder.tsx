export default function Placeholder({ title, note }: { title: string; note: string }) {
  return (
    <div className="page">
      <header>
        <h1>{title}</h1>
        <p className="muted">{note}</p>
      </header>
    </div>
  );
}

type ModeCardProps = {
  title: string;
  description: string;
  active: boolean;
  accent: "lime" | "mint" | "purple";
  onClick: () => void;
};

export function ModeCard({ title, description, active, accent, onClick }: ModeCardProps) {
  return (
    <button className={`mode-card ${accent} ${active ? "active" : ""}`} onClick={onClick}>
      <span className="mode-dot" />
      <strong>{title}</strong>
      <span>{description}</span>
    </button>
  );
}

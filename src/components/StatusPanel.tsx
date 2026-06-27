import { Button } from "./Button";

type Props = {
  status: string;
  shortcut: string;
  transcript: string;
  onPress: () => void;
  onRelease: () => void;
};

export function StatusPanel({ status, shortcut, transcript, onPress, onRelease }: Props) {
  return (
    <section className="status-layout">
      <div className="status-stage">
        <p className="eyebrow">Estado atual</p>
        <h2>{status}</h2>
        <div className={`status-ring ${status.toLowerCase().replace(/\s+/g, "-")}`}>
          <span />
        </div>
        <p>Segure {shortcut} em qualquer app ou use o controle abaixo para testar.</p>
        <div className="action-row centered">
          <Button onMouseDown={onPress} onMouseUp={onRelease} onTouchStart={onPress} onTouchEnd={onRelease}>
            Segurar para falar
          </Button>
        </div>
      </div>
      <div className="panel transcript-panel">
        <p className="eyebrow">Ultima transcricao</p>
        <p>{transcript || "O texto transcrito sera exibido aqui."}</p>
      </div>
    </section>
  );
}

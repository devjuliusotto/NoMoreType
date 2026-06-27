import { Button } from "./Button";

type Mode = "Fast" | "Quality" | "OfflineComplete";

type Settings = {
  onboardingCompleted: boolean;
  mode: Mode;
  shortcut: { accelerator: string };
  whisperBinaryPath?: string | null;
  autoInsert: boolean;
  correctionEnabled: boolean;
};

type SystemProfile = {
  os: string;
  arch: string;
  cpuCores: number;
  recommendedMode: Mode;
  whisperBinaryHint: string;
};

type Props = {
  settings: Settings;
  profile: SystemProfile;
  onChange: (settings: Settings) => void;
  onDownload: () => void;
};

export function SettingsPanel({ settings, profile, onChange, onDownload }: Props) {
  return (
    <section className="settings-grid">
      <div className="panel">
        <p className="eyebrow">Transcricao</p>
        <label className="field">
          <span>Modo</span>
          <select value={settings.mode} onChange={(event) => onChange({ ...settings, mode: event.target.value as Mode })}>
            <option value="Fast">Fast</option>
            <option value="Quality">Quality</option>
            <option value="OfflineComplete">Offline completo</option>
          </select>
        </label>
        <label className="field">
          <span>Whisper binary</span>
          <input
            placeholder={profile.whisperBinaryHint}
            value={settings.whisperBinaryPath ?? ""}
            onChange={(event) => onChange({ ...settings, whisperBinaryPath: event.target.value || null })}
          />
        </label>
        <Button onClick={onDownload}>Baixar modelo do modo atual</Button>
      </div>

      <div className="panel">
        <p className="eyebrow">Automacao</p>
        <label className="toggle-row">
          <span>Inserir texto automaticamente</span>
          <input
            type="checkbox"
            checked={settings.autoInsert}
            onChange={(event) => onChange({ ...settings, autoInsert: event.target.checked })}
          />
        </label>
        <label className="toggle-row">
          <span>Correcao local futura</span>
          <input
            type="checkbox"
            checked={settings.correctionEnabled}
            onChange={(event) => onChange({ ...settings, correctionEnabled: event.target.checked })}
          />
        </label>
      </div>

      <div className="panel">
        <p className="eyebrow">Sistema</p>
        <dl>
          <div><dt>OS</dt><dd>{profile.os}</dd></div>
          <div><dt>Arquitetura</dt><dd>{profile.arch}</dd></div>
          <div><dt>Cores</dt><dd>{profile.cpuCores}</dd></div>
          <div><dt>Recomendado</dt><dd>{profile.recommendedMode}</dd></div>
        </dl>
      </div>
    </section>
  );
}

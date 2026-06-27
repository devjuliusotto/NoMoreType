import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Button } from "./components/Button";
import { ModeCard } from "./components/ModeCard";
import { StatusPanel } from "./components/StatusPanel";
import { SettingsPanel } from "./components/SettingsPanel";

type Mode = "Fast" | "Quality" | "OfflineComplete";
type Screen = "splash" | "onboarding" | "mode" | "download" | "microphone" | "shortcut" | "main" | "settings";
type AppStatus = "Pronto" | "Ouvindo" | "Transcrevendo" | "Corrigindo texto" | "Texto inserido";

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

type MicrophoneTest = {
  ok: boolean;
  deviceName?: string | null;
  sampleRate?: number | null;
  message: string;
};

const modeCopy: Record<Mode, { title: string; description: string; accent: "lime" | "mint" | "purple" }> = {
  Fast: {
    title: "Fast",
    description: "Modelo menor, inicializacao rapida e baixa memoria. Ideal para uso diario.",
    accent: "lime",
  },
  Quality: {
    title: "Quality",
    description: "Melhor equilibrio entre precisao e desempenho em maquinas modernas.",
    accent: "mint",
  },
  OfflineComplete: {
    title: "Offline completo",
    description: "Modelo maior para maxima qualidade local, sem servicos pagos ou nuvem.",
    accent: "purple",
  },
};

function App() {
  const [screen, setScreen] = useState<Screen>("splash");
  const [settings, setSettings] = useState<Settings | null>(null);
  const [profile, setProfile] = useState<SystemProfile | null>(null);
  const [status, setStatus] = useState<AppStatus>("Pronto");
  const [downloadProgress, setDownloadProgress] = useState(0);
  const [microphone, setMicrophone] = useState<MicrophoneTest | null>(null);
  const [transcript, setTranscript] = useState("");
  const [message, setMessage] = useState("");

  useEffect(() => {
    let mounted = true;
    Promise.all([
      invoke<Settings>("get_settings"),
      invoke<SystemProfile>("get_system_profile"),
    ]).then(([loadedSettings, loadedProfile]) => {
      if (!mounted) return;
      setSettings(loadedSettings);
      setProfile(loadedProfile);
      setTimeout(() => {
        setScreen(loadedSettings.onboardingCompleted ? "main" : "onboarding");
      }, 900);
    });

    return () => {
      mounted = false;
    };
  }, []);

  useEffect(() => {
    const unlistenProgress = listen<{ percent?: number | null }>("model-download-progress", (event) => {
      setDownloadProgress(Math.round((event.payload.percent ?? 0) * 100));
    });

    const unlistenPressed = listen("push-to-talk-pressed", () => {
      void startRecording();
    });

    const unlistenReleased = listen("push-to-talk-released", () => {
      void stopAndTranscribe();
    });

    return () => {
      void unlistenProgress.then((fn) => fn());
      void unlistenPressed.then((fn) => fn());
      void unlistenReleased.then((fn) => fn());
    };
  }, [settings]);

  const selectedMode = settings?.mode ?? "Fast";
  const currentMode = useMemo(() => modeCopy[selectedMode], [selectedMode]);

  async function persist(next: Settings) {
    const saved = await invoke<Settings>("save_settings", { settings: next });
    setSettings(saved);
    return saved;
  }

  async function chooseMode(mode: Mode) {
    if (!settings) return;
    await persist({ ...settings, mode });
  }

  async function downloadSelectedModel() {
    if (!settings) return;
    setMessage("Baixando modelo local...");
    setDownloadProgress(1);
    try {
      const path = await invoke<string>("download_model", { mode: settings.mode });
      setMessage(`Modelo pronto: ${path}`);
      setDownloadProgress(100);
      setScreen("microphone");
    } catch (error) {
      setMessage(String(error));
    }
  }

  async function runMicrophoneTest() {
    const result = await invoke<MicrophoneTest>("test_microphone");
    setMicrophone(result);
    setMessage(result.message);
  }

  async function saveShortcut(accelerator: string) {
    const saved = await invoke<Settings>("configure_shortcut", { shortcut: { accelerator } });
    setSettings(saved);
    setMessage(`Atalho ativo: ${saved.shortcut.accelerator}`);
  }

  async function finishOnboarding() {
    const saved = await invoke<Settings>("complete_onboarding");
    setSettings(saved);
    setScreen("main");
  }

  async function startRecording() {
    if (status === "Ouvindo") return;
    setStatus("Ouvindo");
    setTranscript("");
    try {
      await invoke("start_push_to_talk");
    } catch (error) {
      setStatus("Pronto");
      setMessage(String(error));
    }
  }

  async function stopAndTranscribe() {
    if (status !== "Ouvindo") return;
    try {
      await invoke("stop_push_to_talk");
      setStatus("Transcrevendo");
      const text = await invoke<string>("transcribe_latest_sample");
      setTranscript(text);
      setStatus(settings?.correctionEnabled ? "Corrigindo texto" : "Texto inserido");

      // MVP: correction/punctuation will be routed through a future local LLM module.
      if (settings?.autoInsert && text.trim()) {
        await invoke("insert_text", { text });
      }
      setTimeout(() => setStatus("Pronto"), 1000);
    } catch (error) {
      setStatus("Pronto");
      setMessage(String(error));
    }
  }

  if (!settings || !profile || screen === "splash") {
    return <Splash />;
  }

  return (
    <div className="app-shell">
      <aside className="rail">
        <div className="brand-mark">NMT</div>
        <nav>
          <button className={screen === "main" ? "nav-item active" : "nav-item"} onClick={() => setScreen("main")}>Status</button>
          <button className={screen === "settings" ? "nav-item active" : "nav-item"} onClick={() => setScreen("settings")}>Settings</button>
        </nav>
      </aside>

      <main className="page">
        <header className="topbar">
          <div>
            <p className="eyebrow">NoMoreType</p>
            <h1>{screenTitle(screen)}</h1>
          </div>
          <div className={`mode-pill ${currentMode.accent}`}>{currentMode.title}</div>
        </header>

        {screen === "onboarding" && (
          <section className="hero-grid">
            <div className="copy-block">
              <p className="eyebrow">Push to talk</p>
              <h2>Fale. Solte. Cole.</h2>
              <p>
                Um app leve em segundo plano para transcricao local. O MVP prioriza Windows e
                mantem a arquitetura pronta para macOS e Linux.
              </p>
              <Button onClick={() => setScreen("mode")}>Comecar setup</Button>
            </div>
            <SystemCard profile={profile} />
          </section>
        )}

        {screen === "mode" && (
          <section>
            <div className="mode-grid">
              {(Object.keys(modeCopy) as Mode[]).map((mode) => (
                <ModeCard
                  key={mode}
                  active={settings.mode === mode}
                  title={modeCopy[mode].title}
                  description={modeCopy[mode].description}
                  accent={modeCopy[mode].accent}
                  onClick={() => void chooseMode(mode)}
                />
              ))}
            </div>
            <div className="action-row">
              <Button variant="secondary" onClick={() => setScreen("onboarding")}>Voltar</Button>
              <Button onClick={() => setScreen("download")}>Continuar</Button>
            </div>
          </section>
        )}

        {screen === "download" && (
          <section className="panel">
            <p className="eyebrow">Modelo local</p>
            <h2>Download automatico</h2>
            <p>{currentMode.description}</p>
            <div className="progress-track">
              <div className="progress-fill" style={{ width: `${downloadProgress}%` }} />
            </div>
            <p className="small">{downloadProgress}%</p>
            <div className="action-row">
              <Button variant="secondary" onClick={() => setScreen("mode")}>Trocar modo</Button>
              <Button onClick={() => void downloadSelectedModel()}>Baixar modelo</Button>
            </div>
          </section>
        )}

        {screen === "microphone" && (
          <section className="panel">
            <p className="eyebrow">Entrada de audio</p>
            <h2>Teste de microfone</h2>
            <div className={microphone?.ok ? "signal ok" : "signal"} />
            <p>{microphone?.deviceName ?? "Nenhum teste executado"}</p>
            <p className="small">{microphone?.sampleRate ? `${microphone.sampleRate} Hz` : "Verifique permissao e dispositivo padrao."}</p>
            <div className="action-row">
              <Button variant="secondary" onClick={() => setScreen("download")}>Voltar</Button>
              <Button onClick={() => void runMicrophoneTest()}>Testar</Button>
              <Button onClick={() => setScreen("shortcut")}>Continuar</Button>
            </div>
          </section>
        )}

        {screen === "shortcut" && (
          <section className="panel">
            <p className="eyebrow">Atalho global</p>
            <h2>Push-to-talk</h2>
            <p>Padrao: segure Ctrl+Space para gravar, solte para transcrever e colar.</p>
            <label className="field">
              <span>Atalho</span>
              <input
                value={settings.shortcut.accelerator}
                onChange={(event) => setSettings({ ...settings, shortcut: { accelerator: event.target.value } })}
                onBlur={(event) => void saveShortcut(event.target.value)}
              />
            </label>
            <div className="action-row">
              <Button variant="secondary" onClick={() => setScreen("microphone")}>Voltar</Button>
              <Button onClick={() => void finishOnboarding()}>Finalizar</Button>
            </div>
          </section>
        )}

        {screen === "main" && (
          <StatusPanel
            status={status}
            shortcut={settings.shortcut.accelerator}
            transcript={transcript}
            onPress={() => void startRecording()}
            onRelease={() => void stopAndTranscribe()}
          />
        )}

        {screen === "settings" && (
          <SettingsPanel
            settings={settings}
            profile={profile}
            onChange={(next) => void persist(next)}
            onDownload={() => void downloadSelectedModel()}
          />
        )}

        {message && <footer className="message-line">{message}</footer>}
      </main>
    </div>
  );
}

function Splash() {
  return (
    <div className="splash">
      <div className="splash-logo">NoMoreType</div>
      <div className="splash-line" />
    </div>
  );
}

function SystemCard({ profile }: { profile: SystemProfile }) {
  return (
    <div className="panel system-card">
      <p className="eyebrow">Sistema detectado</p>
      <dl>
        <div><dt>OS</dt><dd>{profile.os}</dd></div>
        <div><dt>Arquitetura</dt><dd>{profile.arch}</dd></div>
        <div><dt>CPU</dt><dd>{profile.cpuCores} cores</dd></div>
        <div><dt>Whisper</dt><dd>{profile.whisperBinaryHint}</dd></div>
      </dl>
    </div>
  );
}

function screenTitle(screen: Screen) {
  const titles: Record<Screen, string> = {
    splash: "NoMoreType",
    onboarding: "Onboarding",
    mode: "Modo",
    download: "Modelos",
    microphone: "Microfone",
    shortcut: "Atalho",
    main: "Status",
    settings: "Configuracoes",
  };
  return titles[screen];
}

export default App;

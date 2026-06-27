# NoMoreType

MVP desktop multiplataforma para push-to-talk local: segure um atalho global, fale, solte e o texto transcrito e corrigido no futuro e colado automaticamente no app ativo.

## Stack

- Tauri 2
- React + TypeScript + Vite
- Backend local em Rust
- Audio local via `cpal`
- Modelos `whisper.cpp` baixados localmente
- Sem APIs pagas, Python, Ollama ou CUDA no MVP

## Scripts

```bash
npm install
npm run tauri:dev
npm run tauri:build
```

## Estado do MVP

Implementado:

- Splash screen
- Onboarding inicial
- Escolha de modo: Fast, Quality, Offline completo
- Download de modelos `ggml` do repositório público do `whisper.cpp`
- Teste de microfone
- Configuração de atalho global, padrão `Ctrl+Space`
- Gravação enquanto o atalho está pressionado
- Transcrição local por `whisper-cli` quando o binário está disponível
- Fallback mock explícito quando `whisper.cpp` ainda não foi empacotado
- Inserção por clipboard + paste
- System tray/menu bar
- Settings persistidos localmente
- Arquitetura modular para audio, shortcut, model manager, transcription, insertion, settings, tray, onboarding e design system

## Whisper.cpp

O MVP está preparado para usar `whisper-cli` do `whisper.cpp`.

No Windows, configure em Settings o caminho para `whisper-cli.exe`, ou deixe o binário no `PATH`.

Enquanto o binário não estiver configurado, a transcrição retorna um texto mock documentado no backend. Isso mantém o app funcional para validar onboarding, gravação, atalhos e inserção sem empacotar binários pesados nesta primeira versão.

## Modelos

Os modos usam:

- Fast: `ggml-base.bin`
- Quality: `ggml-small.bin`
- Offline completo: `ggml-medium.bin`

Os arquivos são salvos no diretório de dados do app.

## Próximos passos técnicos

- Empacotar binários `whisper.cpp` por sistema operacional.
- Adicionar conversão/resampling para mono 16 kHz antes de chamar o whisper.
- Melhorar parser de output do `whisper-cli`.
- Adicionar pontuação/correção com LLM local leve, carregado sob demanda.
- Trocar o envio de paste no Windows por API nativa dedicada.
- Assinar instalador Windows.

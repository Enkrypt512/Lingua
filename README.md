# Lingua

[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app) [![Rust](https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white)](https://www.rust-lang.org) [![pnpm](https://img.shields.io/badge/pnpm-12-F69220?logo=pnpm&logoColor=white)](https://pnpm.io) [![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

Lingua is a local desktop app for practising languages. It asks an AI provider of your choice to write multiple-choice exercises, then shows your answer, the correct answer and an explanation for every question. English is the default language to train, and 38 languages are available.

Providers: **Gemini**, **OpenAI** (and any OpenAI-compatible endpoint), **Anthropic** and a local **Ollama**. The interface is available in all 38 languages.

> [!TIP]
> Ollama runs on your machine, so it needs no application programming interface key. The endpoint is optional and defaults to `http://127.0.0.1:11434`.

## Table of contents

- [Features](#features)
- [Requirements](#requirements)
- [Quick start](#quick-start)
- [Scripts](#scripts)
- [Testing](#testing)
- [Project layout](#project-layout)
- [Contributing and bug reports](#contributing-and-bug-reports)
- [No AI agent interaction](#no-ai-agent-interaction)
- [License](#license)
- [Credits](#credits)

## Features

- **Test configuration**: number of questions (1 to 100), category (grammar, vocabulary, conjugation, reading comprehension, general knowledge or mixed), reading-text length (1 to 100 lines), target CEFR level (A1 to C2), test language (38 languages, default English) and AI provider.
- **Exercise style**: the default style writes separate exercises instead of one reading test with different labels.
  - Reading comprehension items are built on a short document (dialogue, interview, radio news, advert, voicemail), followed by one question.
  - Grammar, vocabulary and conjugation items are standalone sentences, usually with one gap (`___`), and need no other context.
  - General knowledge items are standalone questions about the culture of the countries where the language is spoken. The category can be fixed or **mixed**, which rotates comprehension, grammar, vocabulary and conjugation so a test never becomes ten copies of the same exercise. Each item is validated in Rust: a comprehension item must carry its document, and a standalone item must not carry one.
- **Your own material as a style reference**: paste a notes file (or load a `.txt`, `.md` or `.csv` file) and the exercise style samples a few real items from it. The whole bank is never sent, and any generated item that copies, translates or lightly rewrites a reference is rejected and requested again. There is no character limit.
- **Your notes as the question source**: in **Classic** style the whole test is generated from your pasted notes (word lists, translations, lesson notes), which are sent in full.
- **Language and interface**: every test language doubles as an interface language, and all 38 are offered in the switcher. English is the fallback for any missing string.
- **AI providers**: Google Gemini, OpenAI (any base URL such as OpenRouter, DeepSeek, Groq or LM Studio), Anthropic Claude, or Ollama running locally (no key). Structured output goes through each provider's native mechanism, with a fallback to a loose schema when the strict one is rejected.
- **Generation**: questions are produced in batches (2 requests in parallel), validated in Rust, de-duplicated, topped up when the model returns too few, then shuffled. Progress bar and cancellation included.
- **Test**: one question at a time, navigation grid on the side, keyboard shortcuts (`A` to `D`, `1` to `4`, left and right arrows), always-visible timer and an optional countdown that submits at zero.
- **Results**: score ring, estimated level, filters (all, mistakes, correct, unanswered) and a correction for each question with your answer, the correct answer and the explanation.
- **Your API key stays on this machine**: it is sent only to the provider you selected, from Rust, and stored in the local settings file.

## Requirements

- [Node.js](https://nodejs.org) 20 or newer (CI uses Node 22)
- [pnpm](https://pnpm.io) 12 or newer (the repository ships a `pnpm-lock.yaml`)
- [Rust](https://www.rust-lang.org/tools/install) stable, plus the Tauri CLI (`cargo install tauri-cli --locked`)
- The [Tauri 2 system prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform (WebKitGTK on Linux, WebView2 on Windows, Xcode command line tools on macOS). On Arch:

  ```bash
  sudo pacman -S webkit2gtk-4-libs appindicator-gtk3
  ```

- An API key for at least one provider: Gemini (<https://aistudio.google.com/apikey>), OpenAI (<https://platform.openai.com/api-keys>) or Anthropic (<https://console.anthropic.com/settings/keys>), or Ollama running locally (`ollama pull llama3.2`).

> [!NOTE]
> If `pkg-config` comes from Homebrew it does not see the system libraries. The project's `.cargo/config.toml` adds `/usr/lib/pkgconfig` to `PKG_CONFIG_PATH`, and the convenience scripts point `PKG_CONFIG` at the system `pkg-config` when they run on Linux. That fixes the issue without touching your shell.

## Quick start

```bash
git clone https://github.com/Enkrypt512/Lingua.git
cd Lingua
pnpm install
pnpm dev
```

To preview only the interface in a browser, where questions come from the demonstration bank because real AI generation is Tauri-only:

```bash
pnpm preview
```

Convenience scripts are included at the repository root:

- `Run App (Linux+MacOS).sh` / `Run App (Windows).bat` run the app in development or release mode.
- `Build App (Linux+MacOS).sh` / `Build App (Windows).bat` build the desktop bundles.
- `Test App (Linux+MacOS).sh` / `Test App (Windows).bat` run the unit tests. Add `--Watch` or `-w` to rerun them on changes.

## Scripts

| Command                  | Description                                                                         |
| ------------------------ | ----------------------------------------------------------------------------------- |
| `pnpm dev`               | Run the app with `tauri dev`.                                                       |
| `pnpm build`             | Build the optimised binary and packages with `tauri build`.                         |
| `pnpm build:frontend`    | Bundle the TypeScript interface and copy the static files into `dist/`.             |
| `pnpm preview`           | Build the interface and serve `dist/` on <http://localhost:5173> (browser preview). |
| `pnpm typecheck`         | Check the TypeScript sources without emitting files.                                |
| `pnpm test`              | Run the jsdom interface suite once.                                                 |
| `pnpm test:watch`        | Run the jsdom UI suite and rerun it on file changes.                                |
| `pnpm test:rust`         | Run the Rust unit tests (live provider tests are skipped without keys).             |
| `pnpm exec tauri <args>` | Run the Tauri CLI (`dev`, `build`, and so on).                                      |

## Testing

```bash
pnpm typecheck  # check the TypeScript sources
pnpm test       # jsdom interface suite, simulated mode
pnpm test:rust  # cargo test in src-tauri
```

The Rust suite covers schema, prompt and validation unit tests, error mapping and key masking, plus one live round-trip per provider. A live test is skipped silently unless its environment variable is set:

| Provider  | Environment         | Optional overrides                |
| --------- | ------------------- | --------------------------------- |
| Gemini    | `GEMINI_API_KEY`    | none                              |
| OpenAI    | `OPENAI_API_KEY`    | `OPENAI_BASE_URL`, `OPENAI_MODEL` |
| Anthropic | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`                 |
| Ollama    | (local daemon)      | `OLLAMA_HOST`, `OLLAMA_MODEL`     |

```bash
GEMINI_API_KEY=... OPENAI_API_KEY=... ANTHROPIC_API_KEY=... pnpm test:rust
```

Each live test generates a real batch and checks its shape: 4 options, normalised category and level, an explanation, and varied correct-answer positions. Keys are read only from the test environment and are never written to files.

GitHub Actions runs the UI and Rust tests in the **Unit Tests** workflow and compiles the app in the **Build App** workflow.

## Project layout

```
src/                        interface (TypeScript, bundled with esbuild)
├── index.html              the 4 screens: setup, generation, test, results
├── Styles.css              dark theme (Obsidian-style design tokens)
├── Application.ts          state, rendering, timer, shortcuts, corrections
├── Bridge.ts               Tauri bridge and browser fallback
├── Internationalization.ts interface strings (38 languages, English fallback)
├── Languages.ts            the 38 test languages (also the interface languages)
├── Providers.ts            provider metadata (models, key addresses, hints)
├── Types.ts                shared settings, question, provider and result shapes
├── Demonstration Questions.ts  demonstration question bank
├── Locales/                one YAML file per interface language (38)
└── Application Test.ts     jsdom interface test suite (pnpm test)

src-tauri/
├── src/Main.rs             IPC commands (load/save settings, generate, cancel)
├── src/Generate.rs         prompts, JSON schema, parallel batches, validation
├── src/Providers.rs        adapters: Gemini, OpenAI, Anthropic, Ollama
├── src/Settings.rs         local persistence
└── tauri.conf.json         window, CSP, bundle

Build Frontend.ts           bundles the interface into dist/
tsconfig.json               TypeScript configuration

.github/workflows/       CI: tests, builds, PR title validation
```

Settings live in `~/.config/com.Enkrypt512.Lingua/Settings.yaml`: interface language, test language, AI provider, per-provider application programming interface keys, endpoints and models, question count, category, level, timer, passage length, style and the notes material.

## Contributing and bug reports

Contributions, bug reports and suggestions from people are welcome. Please read the [contributing guide](CONTRIBUTING.md) before opening a pull request, and follow the [code of conduct](CODE_OF_CONDUCT.md).

- **Bug reports**: open an issue with reproduction steps, your OS and any console output.
- **Security issues**: report them privately as described in the [security policy](SECURITY.md), not in a public issue.
- **Pull requests**: fork the repository, create a branch, run `pnpm test` and `pnpm test:rust`, then open a PR with a semantic title such as `feat: Add a listening section`.

## No AI agent interaction

> [!WARNING]
> AI agents are not allowed to interact with this repository. Do not use an AI agent to open issues, comment, submit pull requests, generate commits or modify the code. Contributions and reports must be written and submitted by a person. Any interaction that comes from an AI agent will be closed without review. See [AGENT.md](AGENT.md) for the full policy.

## License

This project is released under the **GNU General Public License v3.0 (GPLv3)**. See the [license file](LICENSE) for the full text.

## Credits

- [Tauri](https://tauri.app) for the desktop shell.
- [Gemini](https://ai.google.dev), [OpenAI](https://platform.openai.com), [Anthropic](https://www.anthropic.com) and [Ollama](https://ollama.com) for the question generation.
- [jsdom](https://github.com/jsdom/jsdom) for the offline UI test suite.

Lingua is maintained by Enkrypt512. The source code lives at
<https://github.com/Enkrypt512/Lingua>.

# Contributing to Lingua

Thank you for your interest in contributing to **Lingua**! As an open-source project, we welcome community contributions, bug reports and code improvements from people. AI agents may not interact with this repository; see [AGENT.md](AGENT.md).

Please take a moment to review these guidelines before getting started.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [How Can I Contribute?](#how-can-i-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Suggesting Features](#suggesting-features)
  - [Submitting Pull Requests](#submitting-pull-requests)
- [Project Prerequisites & Setup](#project-prerequisites--setup)
- [Code Style](#code-style)
- [Testing and Checks](#testing-and-checks)
- [Asset Rights](#asset-rights)

## Code of Conduct

Please maintain a respectful, welcoming and collaborative environment. Be constructive in code reviews and respectful when opening issues or discussing design decisions. Check the [Code of Conduct file](CODE_OF_CONDUCT.md) for more information.

## How Can I Contribute?

### Reporting Bugs

If you find a bug or unexpected behavior while using or testing the app:

1. Check the existing issues to ensure it hasn't already been reported.
2. If it's a new bug, open a new issue.
3. Include the following details in your report:
   - **App / Commit Version:** (e.g., `v1.0.0` or a recent commit hash).
   - **System Specs:** OS and version, and whether you ran the desktop app or the browser preview.
   - **Provider:** which AI provider and model were selected, if the bug is in generation.
   - **Steps to Reproduce:** Clear step-by-step instructions.
   - **Expected vs. Actual Behavior.**
   - **Logs / Screenshots:** Attach screenshots, terminal output or the browser console if applicable.

   > [!IMPORTANT]
   > Never paste an application programming interface key in an issue: the app masks keys in its error messages, keep it that way.

### Suggesting Features

Feature requests and ideas for new question types, providers or interface improvements are appreciated!

- Open an issue describing the feature you'd like to see.
- Explain **why** it fits the app and how it affects the learning experience.

### Submitting Pull Requests

1. **Fork the Repository:** Click the "Fork" button at the top right of the repository page.
2. **Clone your Fork:**
   ```bash
   git clone https://github.com/Enkrypt512/Lingua.git
   cd Lingua
   ```
3. **Create a Feature Branch:**
   ```bash
   git checkout -b feature/add-listening-section
   ```
4. **Make and Test Your Changes:** Run the checks described below and verify that the app still builds and runs.
5. **Commit Your Changes:** Write clear, descriptive commit messages.
   ```bash
   git commit -m "Add listening section"
   ```
6. **Push to Your Fork and Open a PR:**
   ```bash
   git push origin feature/add-listening-section
   ```
Submit a pull request targeting the `main` branch of this repository.

7. **Use a Semantic PR Title:** The **Validate PR Title** workflow rejects any pull request whose title does not start with one of the prefixes below, so set the title before opening the PR.

   | Prefix | Use for |
   | ------ | ------- |
   | `feat` | A new feature |
   | `fix` | A bug fix |
   | `docs` | Documentation only |
   | `style` | Formatting only, no code change |
   | `refactor` | Restructuring code with no behavior change |
   | `test` | Adding or fixing tests |
   | `chore` | Maintenance, CI, and dependency updates |

For example: `feat: Add listening section`

## Project Prerequisites & Setup

- **Node.js:** 20 or newer (CI uses Node 22).
- **pnpm:** 12 or newer. Use pnpm for every command; the repository ships a `pnpm-lock.yaml` and CI installs with `--frozen-lockfile`. Do not commit a `package-lock.json`.
- **Rust:** stable toolchain, for the Tauri backend.
- **System dependencies:** the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform.

Install dependencies from the lockfile and start the app:

```bash
pnpm install
pnpm dev
```

To work on the interface without the desktop shell, use `pnpm preview` and open the printed address. Real AI generation only happens inside the Tauri app; the browser preview uses the demonstration question bank.

The app stores its settings in `~/.config/com.Enkrypt512.Lingua/Settings.yaml`.

> [!WARNING]
> Application programming interface keys are only sent to the provider the user selected, from Rust. Never add code that logs them, and never commit that file or a real key.

## Code Style

When you edit a file, keep the existing conventions; matching the surrounding code matters more than any external style guide.

### File and folder names

Frontend files use Title Case with spaces between words: `Application.ts`, `Bridge.ts`, `Internationalization.ts`, `Languages.ts`, `Providers.ts`, `Types.ts`, `Demonstration Questions.ts`, `Application Test.ts` and `Build Frontend.ts`. `index.html`, `Styles.css` and configuration files keep their expected names. Rust modules are `Generate.rs`, `Providers.rs`, `Settings.rs` and `Main.rs`. GitHub community files keep their mandated names (`README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `LICENSE`, `pull_request_template.md`, `bug_report.md`, `feature_request.md`).

### TypeScript

- Indent with **2 spaces**; use **double quotes** and semicolons.
- `PascalCase_With_Underscores` for functions, variables, parameters and exported constants (`Create_Element`, `Default_Settings`, `Provider_Keys`). Local loop variables use the same rule.
- Import local modules with their `.ts` extension so the Node test runner and the bundler resolve them the same way.
- Describe shared data shapes in `Types.ts`; do not repeat a settings, question or provider shape in several files.
- Spell abbreviations out in identifiers: `applicationProgrammingInterfaceKey`, `baseUniformResourceLocator`, `userInterfaceLanguage`, `keyUniformResourceLocatorKey`. External names such as `JSON`, `GEMINI_API_KEY` and HTTP header names keep their published spelling.
- Every user-facing string goes through `Translate("key")` and lives in `src/Locales/*.yaml`; do not hardcode labels, placeholders or error messages in `Application.ts`.
- When you add a translation key, add it to the English file and to **every** locale file. Keep `{name}` placeholders identical across languages. Untranslated locales may temporarily keep the English text, but the key must exist everywhere.
- Interface text is inserted with `textContent` or the existing DOM helpers; the only `innerHTML` use is the static icon map. Never insert user or model text as HTML.
- Keep functions focused and export only what other modules need.

```ts
function Clamp_Integer(Value: unknown, Minimum: number, Maximum: number, Fallback: number): number {
  let Number_Value = parseInt(String(Value), 10);
  if (Number.isNaN(Number_Value)) return Fallback;
  return Math.min(Maximum, Math.max(Minimum, Number_Value));
}
```

### Interface strings

Interface text lives in `src/Locales/`, one YAML file per language, with the English file as the reference. Keys are dotted (`Style.Hint`, `Errors.No_Questions`). Use a hyphen or a comma instead of punctuation that some fonts render inconsistently.

### Rust

Follow `cargo fmt` formatting. Keep the command surface in `src-tauri/src/Main.rs` small and delegate to the modules: prompts and validation in `Generate.rs`, transport in `Providers.rs`, persistence in `Settings.rs`. Validation that a generated item must pass belongs in `Generate.rs` and needs a unit test.

### Tests

- Add or update tests for any behaviour change, especially prompt rules, parsing/validation, settings migration and the setup screen.
- Rust tests live in the `#[cfg(test)]` module of the file they cover; interface tests live in `src/Application Test.ts`.
- Tests must not hit the network or launch Tauri; live provider tests are skipped unless their key is in the environment.
- Do not weaken or skip a test to make CI pass; fix the cause.

## Testing and Checks

Pull requests are checked by the **Unit Tests** workflow (UI suite and Rust unit tests) and the **Build App** workflow (Tauri compilation). Run the same checks locally before pushing:

```bash
pnpm typecheck
pnpm build:frontend
pnpm test
pnpm test:rust
cargo fmt --manifest-path src-tauri/Cargo.toml --check
```

Test expectations:

- A change to the exercise brief must keep the item-shape tests passing: a comprehension item carries a document, and a grammar, vocabulary, conjugation or culture item must not.
- A change to a locale object must keep the key set identical to English.
- Do not commit generated screenshots, build output or a settings file.

## Asset Rights

By contributing to this repository:

1. **Code License:** You agree that all code contributions will be licensed under the [GNU General Public License v3.0 (GPLv3)](LICENSE).
2. **Third-Party Assets:** Any icons, screenshots or other assets added must be redistributable (CC0 / public domain or a compatible license). Provide proper attribution in the `README.md` for any added assets.
3. **Scraped Material:** Do not commit a bank of copied exercises or any other scraped material. It belongs to its original publisher and must stay on the user's machine.

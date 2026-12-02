**PR title must start with one of:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

Example: `feat: Add listening section`

> The **Validate PR Title** check rejects any pull request whose title does not follow this format, so set the title before you open the PR.

## Description
Provide a brief summary of the changes introduced in this pull request.

## Type of Change
- [ ] Bug Fix
- [ ] New Feature
- [ ] Performance / Refactoring
- [ ] Documentation
- [ ] Tests / CI

## Related Issue(s)
Link the issue(s) resolved or impacted by this PR. E.g., "Fixes #12" or "Closes #45".

## Checklist
- [ ] `pnpm test` passes
- [ ] `pnpm test:rust` passes
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml --check` passes
- [ ] New user-facing strings were added to every locale in `src/Locales/`
- [ ] No API key, settings file or build output is included

## Screenshot(s)
Attach screenshots showing off the change(s), if the UI changed.

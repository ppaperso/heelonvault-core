# Contribution Guide

Language: EN | [FR](CONTRIBUTING.fr.md)

Thanks for contributing to HeelonVault.

## Scope of external contributions

The complete HeelonVault workspace is in this public repository.
**External contributions are limited to**:

- the `heelonvault-core` crate (`crates/heelonvault-core/`): models,
  repositories, services, translations and their tests;
- the documentation (`docs/` and the Markdown files at the repository root).

The GTK application (`crates/heelonvault-app/`), the other crates, the CI
workflows, packaging and release are changed by the maintainers. To propose a
change there, open an issue that describes the need: a maintainer implements it
or agrees on another approach with you.

This scope applies to all external contributors, including contractors.

## Getting started

Build details and the internals are described in the
[development guide](docs/internal/DEVELOPMENT.md) and in
[ARCHITECTURE.en.md](docs/ARCHITECTURE.en.md).

To check the library independently, run:

```bash
scripts/check-core-standalone.sh            # fmt, clippy, clippy-secure, tests
scripts/check-core-standalone.sh --semver   # + cargo semver-checks (needs cargo-semver-checks)
```

The script copies the crate into a separate workspace (by default
`~/.cache/heelonvault/core-standalone`) and runs the same quality gates as CI
there. It never modifies your checkout.

## Workflow

1. **Issue first**: every non-trivial change starts from an issue, in which the
   need and the approach are agreed before coding. Typo and wording fixes in the
   documentation can skip it.
2. **Fork** the repository on GitHub and clone your fork.
3. **Topic branch** from an up-to-date `main`, one subject per branch, named
   `<type>/<short-subject>`, for example `fix/csv-import-bom` or
   `docs/update-guide-proxy`. Types: `feat`, `fix`, `docs`, `refactor`, `test`,
   `chore`.
4. **Commit** small, focused changes. Rebase on `main` rather than merging
   `main` into your branch.
5. **Open a pull request** from your branch to `main` and fill in the template.
   Open it as a draft while it is not ready for review.

Nobody pushes directly to `main`: it is protected and only accepts pull
requests.

### Language

Commit messages, pull requests, code reviews and code comments are written in
**English**. Issues may be opened in English or French. User-facing
documentation stays bilingual (FR and EN).

## Code standards

- Follow the existing style, naming and module layout.
- No `unwrap()` / `expect()` (banned by `clippy.toml`), no `unsafe`, no warning:
  CI builds with `-D warnings`. Use typed errors (`thiserror`).
- No `#[allow(...)]` to silence a lint without a written rationale.
- Never let a secret value reach the UI layer, a log or an error message.
- Add tests for repository and service behaviour changes
  (`crates/heelonvault-core/tests/`).
- Changes to the public API of `heelonvault-core` follow semver: prefer default
  trait methods, `#[non_exhaustive]` and deprecation over breaking changes
  ([RELEASING.en.md](docs/internal/RELEASING.en.md)).
- No new dependency without discussing it in the issue first. Do not commit
  secrets or personal data.

## Pull requests

The [pull request template](.github/pull_request_template.md) holds the
checklist. In short:

- the PR links its issue (`Closes #123`) and covers a single subject;
- the quality gates pass, and the PR description lists the validation commands
  you ran;
- `sbom.cyclonedx.json` is regenerated if dependencies changed;
- user-visible changes are reflected in the changelog (FR and EN) and in the
  relevant guide (`docs/QUICKSTART*`, `docs/USER_GUIDE*`, `docs/UPDATE_GUIDE*`);
- security-sensitive changes are justified in the PR description.

The PR title becomes the commit message on `main` (squash merge): write it as
`<type>(<scope>): <summary>`, for example
`fix(import): accept a UTF-8 BOM in CSV headers`.

### Continuous integration on a fork

Fork pull requests run the full workspace CI as well as the
**`heelonvault-core (standalone)`** checks.

## Review and merge

- **Who reviews and merges**: only the maintainer listed in
  [GOVERNANCE.md](GOVERNANCE.md). Contributors do not merge, including their own
  pull requests.
- **Merge conditions**, all required:
  1. the full CI (`check, clippy, fmt, test`) is green on the commit being
     merged;
  2. every review conversation is resolved;
  3. the maintainer has explicitly approved the pull request.
- **Merge method**: squash only. The branch is deleted after the merge.
- Any new push dismisses a previous approval: the maintainer reviews the latest
  changes again.
- **Fork pull requests**: the maintainer reviews and squash-merges the pull
  request when all merge conditions are met.
- Expect a first answer within five working days. A pull request with no
  activity from its author for 90 days may be closed; it can be reopened at any
  time.

## Documentation

`docs/` is published on
[doc.heelonvault.heelonys.fr](https://doc.heelonvault.heelonys.fr);
`docs/internal/` is for maintainers and is not published. Keep both languages in
sync.

## Code of conduct

Participation in this project is governed by the [code of
conduct](CODE_OF_CONDUCT.en.md).

## Security reports

Do not open a public issue for security vulnerabilities: see
[SECURITY.md](SECURITY.md). Contact: `security@heelonys.fr`

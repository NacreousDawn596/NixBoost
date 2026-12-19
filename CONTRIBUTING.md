# Contributing to NixBoost

Thank you for considering a contribution. This guide describes the standards expected for issues, code changes, tests, documentation, and pull requests.

## Before you start

1. Check existing issues and pull requests to avoid duplicating work.
2. For larger changes, open an issue first and describe the user problem, intended behavior, and compatibility implications.
3. Keep pull requests focused. A feature, its tests, and its documentation belong together; unrelated formatting changes do not.

## Project principles

### Nix remains the source of truth

NixBoost is a frontend, not a replacement package manager. Use supported Nix commands and installable references rather than reimplementing Nix evaluation or store behavior.

### Preserve safe defaults

- Keep unfree packages disabled unless the user explicitly opts in.
- Keep impure evaluation disabled unless explicitly requested or configured.
- Do not silently turn a package candidate into an installation.
- Treat removal, rollback, generation deletion, and garbage collection as consequential operations. Make previews and confirmation behavior clear.

### Make sources explicit

Preserve user-supplied flake references such as `github:owner/repo#app`, `git+https://...`, and local paths. Do not rewrite an explicit source into a nixpkgs attribute. Bare package names may use the documented nixpkgs-first resolution path.

### Keep process execution safe

Use `std::process::Command` or `tokio::process::Command` with argument vectors. Do not build shell command strings from user input or invoke a shell just to pass arguments.

### Keep behavior observable

Return useful errors, include the failed Nix command context where practical, and avoid reporting success when a child process failed. Invalidate affected cache entries after successful mutations.

## Development setup

The repository includes a `shell.nix` with Cargo, rustc, pkg-config, and OpenSSL.

```bash
git clone https://github.com/NacreousDawn596/NixBoost.git
cd NixBoost
nix-shell

cargo build
cargo test --locked
cargo clippy --all-targets --locked
```

For a release build:

```bash
cargo build --release --locked
```

## Code guidelines

- Follow Rust stable and the repository's existing module structure.
- Prefer small, cohesive functions and clear domain types.
- Use `anyhow` for application-level context and the existing typed errors where appropriate.
- Avoid panics in normal command paths; return actionable errors.
- Keep async network and process operations non-blocking.
- Make new CLI options self-describing and add help text.
- Preserve existing CLI conventions unless the change explicitly migrates them.
- Add unit tests for parsing, source normalization, policy handling, and pure logic. Isolate tests from the user's actual Nix profile and store.
- Update the README or the relevant documentation page when behavior or commands change.

## Formatting and checks

Run formatting on the Rust files you changed. For example:

```bash
rustfmt --edition 2021 --check src/path/to/changed_file.rs
cargo test --locked
cargo clippy --all-targets --locked
```

The current CI formatting check is scoped to the newly added GitHub module because older files in the repository have pre-existing rustfmt differences. Avoid formatting the entire legacy codebase as part of an unrelated change.

For documentation changes:

```bash
python -m pip install -r requirements-docs.txt
mkdocs build --strict
```

## Pull request checklist

Before requesting review, confirm that:

- [ ] The change solves a clearly described problem.
- [ ] Nix installables and source references are preserved correctly.
- [ ] Unfree and impure behavior remains opt-in.
- [ ] Failure paths return a non-zero/error result where appropriate.
- [ ] Tests cover the new behavior.
- [ ] Relevant documentation and examples are updated.
- [ ] No secrets, personal tokens, generated build output, or unrelated files are included.
- [ ] CI passes.

Target pull requests at the `master` branch. Include a concise summary, the reasoning behind the change, user-visible examples, and any migration or compatibility notes.

## Documentation contributions

User documentation lives in `docs/` and is built with MkDocs Material. Update `mkdocs.yml` navigation when adding a new page. Prefer short task-oriented sections, runnable examples, explicit warnings for destructive operations, and links to the command reference.

## License

By contributing, you agree that your contributions are distributed under the project's GPL-3.0 license.

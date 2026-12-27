# Development

NixBoost is written in Rust (edition 2021) and organized into small modules around the CLI, configuration, caching, package operations, search, system utilities, and output.

## Prerequisites

- Rust stable and Cargo.
- `pkg-config`.
- OpenSSL development headers and libraries.
- Nix for testing the Nix integration locally.

The repository provides a `shell.nix` development environment:

```bash
nix-shell
```

## Build and test

```bash
cargo build
cargo build --release --locked
cargo test --locked
cargo clippy --all-targets --locked
```

Build the Nix flake package:

```bash
nix build .#packages.x86_64-linux.default
```

## Repository layout

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | CLI orchestration and command handlers |
| `src/cli/` | Clap argument and subcommand definitions |
| `src/core/` | Configuration, domain types, and typed errors |
| `src/package/` | Nix profile operations and package metadata |
| `src/nur/` | NUR index loading, search, and install |
| `src/github/` | GitHub repository search and flake reference normalization |
| `src/search/` | Fuzzy matching and multi-source search primitives |
| `src/cache/` | SQLite and in-memory cache implementation |
| `src/system/` | Generations, garbage collection, and health checks |
| `src/network/` | HTTP client and retry behavior |
| `src/ui/` | Output formatting and progress indicators |
| `src/utils/` | Update and news helpers |
| `docs/` | User and contributor documentation |

## Working on CLI commands

When adding or changing a command:

1. Define the arguments and help text in `src/cli/args.rs`.
2. Add the handler in `src/main.rs` or the relevant module.
3. Pass Nix installables as argument vectors; never interpolate user input into a shell command.
4. Preserve explicit sources and keep unfree/impure policy opt-in.
5. Add tests for parsing and pure logic.
6. Update the command reference and usage guide.

## CI

The Rust workflow runs:

- Formatting checks for the newly introduced GitHub module.
- `cargo test --locked`.
- `cargo clippy --all-targets --locked`.

The formatting gate is scoped because older files in the repository have pre-existing rustfmt differences. Format the files you touch rather than introducing a broad formatting-only diff.

The documentation workflow builds the MkDocs site with strict mode on pull requests. Changes merged to `master` are deployed to GitHub Pages.

Before the first deployment, either enable the Pages workflow source in the repository settings (**Settings → Pages → Build and deployment → Source → GitHub Actions**) or add a `PAGES_TOKEN` repository secret so the workflow can enable Pages itself. The token must belong to a repository administrator and be a personal access token with repository access and Pages write permission, or a GitHub App token with `administration:write` and `pages:write`. The workflow uses its `GITHUB_TOKEN` for deployment after Pages is enabled. See [GitHub's publishing-source instructions](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).

## Documentation development

```bash
python -m pip install -r requirements-docs.txt
mkdocs serve
```

Open the local address printed by MkDocs. Build the deployable site with:

```bash
mkdocs build --strict
```

Add new pages to `mkdocs.yml` navigation and link related pages so users can move between concepts and task instructions.

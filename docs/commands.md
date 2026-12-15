# Command reference

The command line is designed around familiar short options, with subcommands for more advanced operations. Run `nixboost --help` or `nixboost <subcommand> --help` for help from the installed binary.

## Package operations

| Command | Purpose |
| --- | --- |
| `nixboost -Ss <query>` | Search nixpkgs. `-Ss` combines install/search flags. |
| `nixboost -Ss --all-sources <query>` | Search nixpkgs and append NUR results. |
| `nixboost -A <query>` | Search NUR directly. |
| `nixboost -S <package...>` | Install package names into the current user's profile; NixBoost checks nixpkgs and then NUR. |
| `nixboost -S <installable>` | Install an explicit flake reference or path. |
| `nixboost -R <package...>` | Remove profile entries, with confirmation by default. |
| `nixboost -l` | List installed profile entries. |
| `nixboost info <package>` or `nixboost -i <package>` | Display package metadata when available. |

Examples:

```bash
nixboost -Ss 'code editor'
nixboost -Ss --all-sources browser --max-results 20
nixboost -S firefox git
nixboost -S 'github:owner/repo#packages.x86_64-linux.default'
nixboost -R firefox --yes
nixboost -i firefox
```

## Global options

| Option | Meaning |
| --- | --- |
| `--allow-unfree` | Permit unfree nixpkgs packages for this invocation; also enables impure evaluation. |
| `--impure` | Allow impure flake evaluation for this invocation. |
| `--dry-run` | Preview supported operations without applying the requested mutation. |
| `-y, --yes` | Skip interactive confirmation where a command prompts. |
| `-v, --verbose` | Enable debug-level output. |
| `-q, --quiet` | Reduce application logging/output. |
| `--no-update-check` | Skip the startup update check. |
| `--max-results <N>` | Maximum number of nixpkgs/combined search results displayed (default: 50). |
| `--no-cache` | Disable the cache for the invocation. |
| `--clear-cache` | Clear cache before continuing. |
| `--cache-stats` | Print cache statistics. |
| `--output <human|json|plain>` | Select an output mode where supported. |
| `--all-sources` | Include NUR results in a `-Ss` search. |

## GitHub

```bash
# Search GitHub repositories (limit defaults to 10)
nixboost github search home-manager

# Set result limit
nixboost github search nixos editor --limit 20

# Install a GitHub flake's default output
nixboost github install owner/repo

# Install a named output
nixboost github install owner/repo \
  --attribute packages.x86_64-linux.default
```

Accepted install targets include `OWNER/REPO`, `github:OWNER/REPO`, GitHub repository URLs, and explicit Nix flake references supported by the helper. A selected attribute must exist in the repository's flake outputs.

## Nix helpers

| Command | Purpose |
| --- | --- |
| `nixboost nix shell <installable...>` | Start a temporary environment with packages. |
| `nixboost nix run <installable> [-- args...]` | Run an application. |
| `nixboost nix develop <flake>` | Enter a flake development shell. |
| `nixboost nix flake-show <flake>` | Show the outputs exposed by a flake. |
| `nixboost nix doctor` | Run `nix doctor`. |

Examples:

```bash
nixboost nix shell ripgrep fd
nixboost nix run nixpkgs#hello
nixboost nix run nixpkgs#hello -- --help
nixboost nix develop .
nixboost nix flake-show github:owner/repo
nixboost nix doctor
```

## Generation management

```bash
nixboost generation list
nixboost generation list --limit 10
nixboost generation diff 10 15
nixboost generation rollback
nixboost generation rollback 10
nixboost generation delete --keep 5
```

Generation commands use the `nix-env` profile-generation interface. Availability and results depend on the profile layout on the system.

## Cache management

```bash
nixboost cache stats
nixboost cache clear
nixboost cache prune
nixboost --cache-stats
nixboost --no-cache -Ss firefox
```

The `cache verify` subcommand is currently a placeholder and does not perform an integrity verification.

## Configuration management

```bash
nixboost config show
nixboost config init
nixboost config init --force
nixboost config edit
nixboost config validate
nixboost config path
```

## System operations

```bash
nixboost system health
nixboost system gc --dry-run
nixboost system gc --keep-generations 3
nixboost system verify
nixboost system optimize
nixboost system disk-usage
```

Use `--dry-run` before garbage collection. See [system operations](system-operations.md) for important details.

## Top-level utility flags

```bash
nixboost --news
nixboost --history
nixboost --health
nixboost --clean --dry-run
nixboost --clean
```

**Warning:** `nixboost --clean` runs `nix-collect-garbage -d`. It can delete old generations as well as unreachable store paths. Review the preview and your rollback needs first.

## Shell completions

```bash
nixboost completions bash
nixboost completions zsh
nixboost completions fish
nixboost completions powershell
nixboost completions elvish
```

Redirect the generated output to the completion path used by your shell. See [getting started](getting-started.md) for the first-run workflow.

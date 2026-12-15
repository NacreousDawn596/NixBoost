# Configuration

NixBoost reads a TOML configuration file from the user's XDG config directory:

```text
${XDG_CONFIG_HOME:-~/.config}/nixboost/config.toml
```

Ask NixBoost for the exact path on your machine:

```bash
nixboost config path
```

## Create and edit the configuration

```bash
nixboost config init
nixboost config edit
nixboost config show
nixboost config validate
```

The configuration loader creates a default configuration if the file does not yet exist. `config init --force` overwrites the existing file; back it up first if you have custom values.

## Nix evaluation policy

The `[nix]` section controls the two policy settings:

```toml
[nix]
allow_unfree = false
impure = false
```

Both settings default to `false`.

### Allow unfree packages

For one command:

```bash
nixboost --allow-unfree -S vscode
```

Or persistently:

```toml
[nix]
allow_unfree = true
impure = false
```

Allowing unfree packages sets `NIXPKGS_ALLOW_UNFREE=1` for Nix child processes and enables `--impure` for the relevant evaluation. This is necessary for environment-derived nixpkgs configuration to be visible during flake evaluation.

This setting only allows Nixpkgs to consider packages marked unfree. You remain responsible for reviewing and complying with each package's license.

### Enable impure evaluation

For one command:

```bash
nixboost --impure -S 'github:owner/repo#my-package'
```

Or persistently:

```toml
[nix]
allow_unfree = false
impure = true
```

Impure evaluation allows flakes and expressions to depend on environment or local state that pure evaluation would restrict. Use it only when the source requires it.

## Environment variables

| Variable | Effect |
| --- | --- |
| `NIXBOOST_ALLOW_UNFREE=1` | Allow unfree nixpkgs packages. |
| `NIXPKGS_ALLOW_UNFREE=1` | Also recognized as the nixpkgs unfree opt-in. |
| `NIXBOOST_IMPURE=1` | Enable impure evaluation. |
| `NIXBOOST_NO_CACHE` | Disable caching for the process. |
| `NIXBOOST_NO_COLORS` | Disable colored output. |
| `NO_COLOR` | Standard no-color switch; disables colored output. |
| `NIXBOOST_TIMEOUT=<seconds>` | Override the configured HTTP timeout value. |
| `HTTPS_PROXY` / `HTTP_PROXY` | Configure the HTTP proxy. |
| `GITHUB_TOKEN` / `GH_TOKEN` | Optional credentials for GitHub API requests. |

Boolean policy environment values accept `1`, `true`, `yes`, or `on` (case-insensitive). Use `0` or `false` to explicitly disable them.

## Cache

Caching can be disabled for a single command:

```bash
nixboost --no-cache -Ss firefox
```

Clear cached data:

```bash
nixboost cache clear
```

Inspect cache statistics:

```bash
nixboost cache stats
```

The default cache directory is under the user's XDG cache directory:

```text
${XDG_CACHE_HOME:-~/.cache}/nixboost
```

## Output and terminal behavior

```bash
nixboost -Ss firefox --output human
nixboost -Ss firefox --output json
nixboost -Ss firefox --output plain
```

Output modes apply where the selected command supports structured output. `NO_COLOR` and `NIXBOOST_NO_COLORS` disable ANSI colors.

## Safe configuration practices

- Keep `allow_unfree` and `impure` disabled unless required.
- Keep tokens in your shell environment or a secret manager, never in a tracked TOML file.
- Back up `config.toml` before using `config init --force`.
- Use `config validate` after manual edits.

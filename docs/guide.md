# User guide

This guide focuses on common tasks rather than listing every available flag.

## Search before installing

Search nixpkgs:

```bash
nixboost -Ss firefox
```

Search NUR directly:

```bash
nixboost -A firefox
```

Search both sources in a single nixpkgs search flow:

```bash
nixboost -Ss --all-sources browser
```

Use `--max-results` to limit displayed nixpkgs/combined search results:

```bash
nixboost -Ss --all-sources browser --max-results 20
```

NUR results depend on the NUR search index being reachable and up to date. GitHub repository search is a separate discovery command.

## Install packages

```bash
nixboost -S firefox
nixboost -S firefox git ripgrep
```

NixBoost sends package operations to `nix profile install`. These commands modify the current user's profile; they do not modify a NixOS system configuration.

For packages that are not found in nixpkgs, NixBoost attempts NUR. If a plain name also fails in NUR, GitHub results can help you find a project to inspect. GitHub candidates are suggestions, not verified package outputs.

## Install a flake

You can pass an explicit Nix installable to `-S`:

```bash
nixboost -S 'github:owner/repo#packages.x86_64-linux.default'
```

Or use the GitHub helper:

```bash
nixboost github search home-manager
nixboost github install owner/repo
nixboost github install owner/repo \
  --attribute packages.x86_64-linux.default
```

The repository must expose the selected output. Inspect its README and flake outputs before installing.

## Remove a profile entry

```bash
nixboost -R firefox
```

NixBoost asks for confirmation unless you pass `--yes`. You can preview the action with `--dry-run`.

## Run tools without installing them into your profile

NixBoost exposes common Nix commands:

```bash
# Temporary environment with packages
nixboost nix shell ripgrep fd

# Run an app
nixboost nix run nixpkgs#hello

# Enter the development shell declared by the current flake
nixboost nix develop .

# Inspect flake outputs
nixboost nix flake-show github:owner/repo
```

These commands are wrappers around the corresponding `nix` commands. NixBoost passes arguments directly rather than through a shell.

## Work with unfree software

Unfree packages are opt-in:

```bash
nixboost --allow-unfree -S vscode
```

This enables `NIXPKGS_ALLOW_UNFREE=1` and impure evaluation for the invocation. It does not change the license terms of the software. Read [Nix evaluation policy](configuration.md#nix-evaluation-policy).

## Useful everyday commands

```bash
nixboost -l                   # List installed profile entries
nixboost info firefox         # Package information
nixboost --history            # Recent generations
nixboost --health             # System health checks
nixboost --cache-stats        # Cache statistics
nixboost config show          # Current configuration
nixboost completions zsh      # Print zsh completions
```

See the [full command reference](commands.md) for all options.

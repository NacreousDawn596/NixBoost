# Troubleshooting

Start by collecting the command, Nix version, NixBoost version, and relevant error output. Run with `--verbose` when additional application diagnostics are useful.

## Nix command or flake errors

Check that Nix is available:

```bash
nix --version
nix doctor
```

Flake-based commands require the relevant Nix experimental features. Enable `nix-command` and `flakes` in your Nix configuration if they are not already enabled.

If an installable fails, verify the reference and the attribute:

```bash
nix flake show github:owner/repo
nixboost github install owner/repo --attribute packages.x86_64-linux.default
```

The output attribute must exist for your system. Some flakes expose only a default package, an app, a development shell, or no installable package at all.

## Unfree package evaluation fails

For a package marked unfree, opt in explicitly:

```bash
nixboost --allow-unfree -S package-name
```

This sets the nixpkgs unfree environment variable and enables impure evaluation for that invocation. If you configured `NIXPKGS_ALLOW_UNFREE` yourself, remember that a flake may require `--impure` before environment-based configuration is read.

## GitHub API rate limits

GitHub repository search can be rate-limited. Set `GITHUB_TOKEN` or `GH_TOKEN` in your environment to authenticate API requests:

```bash
export GITHUB_TOKEN=...
nixboost github search home-manager
```

Treat the token as a secret. Do not paste it into an issue, commit it, or save it in a tracked file.

## NUR search or fallback fails

NUR discovery needs network access to download its package index. Check your connection and retry. You can search nixpkgs separately to determine whether the issue is specific to NUR:

```bash
nixboost -Ss package-name
nixboost -A package-name
```

A package not appearing in NUR does not prove it is unavailable elsewhere.

## Stale or unexpected search results

Search results are cached. Try a one-off search without the cache:

```bash
nixboost --no-cache -Ss package-name
```

Or clear the cache:

```bash
nixboost cache clear
```

## OpenSSL or pkg-config build errors

When building from source, confirm that OpenSSL development files and `pkg-config` are installed and discoverable. On NixOS, enter the provided development shell:

```bash
nix-shell
cargo build --release --locked
```

## Configuration cannot be parsed

Inspect the active file path and validate the TOML:

```bash
nixboost config path
nixboost config validate
nixboost config show
```

Back up your config before replacing it with `nixboost config init --force`.

## Garbage collection or rollback concerns

Preview before cleaning:

```bash
nixboost --clean --dry-run
nixboost generation list
```

The actual `nixboost --clean` operation uses `nix-collect-garbage -d` and can delete old generations. If you may need a generation for rollback, retain it before running cleanup.

## Still stuck?

Open an [issue](https://github.com/NacreousDawn596/NixBoost/issues) with a concise reproduction, expected behavior, actual behavior, and relevant logs. Remove secrets, access tokens, and private system information first.

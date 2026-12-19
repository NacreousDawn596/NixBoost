# NixBoost

**A Rust-powered command-line frontend for Nix and NixOS.**

NixBoost brings a familiar, package-manager-style workflow to Nix: search packages, install and remove profile entries, explore NUR and GitHub projects, and manage common system tasks without replacing the Nix tools underneath.

<p align="left">
  <a href="https://nacreousdawn596.github.io/nixboost/"><strong>Documentation</strong></a>
  ·
  <a href="https://github.com/NacreousDawn596/NixBoost/releases"><strong>Releases</strong></a>
  ·
  <a href="https://github.com/NacreousDawn596/NixBoost/issues"><strong>Issues</strong></a>
</p>

[![CI](https://github.com/NacreousDawn596/NixBoost/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/NacreousDawn596/NixBoost/actions/workflows/ci.yml)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)

---

## Overview

NixBoost is a frontend around the existing Nix command-line tools. Package installation and removal are still performed by Nix; NixBoost adds source discovery, consistent commands, caching, clearer output, and system utilities.

### What it includes

- **Package discovery:** search nixpkgs, query the Nix User Repository (NUR), or search GitHub repositories.
- **Source-aware installation:** install nixpkgs packages, NUR packages, or explicit flake installables.
- **Fallback discovery:** when a plain package name cannot be installed from nixpkgs or NUR, NixBoost can show GitHub candidates. It does not silently install an arbitrary repository.
- **Nix policy controls:** opt in to unfree packages or impure evaluation per command, or configure those policies persistently.
- **Profile management:** install, remove, and list user-profile packages.
- **System utilities:** inspect generations, preview garbage collection, run health checks, and inspect store usage.
- **CLI ergonomics:** dry runs, confirmations, human/JSON/plain output modes, cache controls, and shell completions.

NixBoost is not a replacement for NixOS declarative configuration. For packages that should be part of a system configuration, continue to manage them through your NixOS configuration and rebuild your system.

## Installation

### Install from the flake

With Nix flakes and the `nix-command` experimental feature enabled:

```bash
nix profile install github:NacreousDawn596/NixBoost
```

This installs NixBoost into the current user's Nix profile.

### Build from source

Requirements: a Rust stable toolchain, Cargo, `pkg-config`, and OpenSSL development files.

```bash
git clone https://github.com/NacreousDawn596/NixBoost.git
cd NixBoost

# Optional: enter the repository's Nix development shell
nix-shell

cargo build --release --locked
./target/release/nixboost --version
```

To run the test suite:

```bash
cargo test --locked
```

## Quick start

```bash
# Search nixpkgs
nixboost -Ss firefox

# Search nixpkgs and NUR together
nixboost -Ss --all-sources browser

# Install one or more packages into your user profile
nixboost -S firefox git

# Search NUR directly
nixboost -A some-package

# List and remove profile entries
nixboost -l
nixboost -R firefox

# Preview a potentially destructive garbage collection
nixboost --clean --dry-run
```

### Install from GitHub

```bash
# Search GitHub repositories
nixboost github search home-manager

# Install a repository's default flake output
nixboost github install owner/repo

# Select a specific flake output
nixboost github install owner/repo \
  --attribute packages.x86_64-linux.default
```

A GitHub search result is a repository candidate, not proof that the repository exposes a usable flake output. Check the project's flake and choose the correct output attribute before installing.

### Unfree packages and impure evaluation

Both policies are disabled by default.

```bash
# Permit nixpkgs packages marked unfree for this invocation
nixboost --allow-unfree -S vscode

# Enable impure evaluation for a flake
nixboost --impure -S 'github:owner/repo#my-package'
```

`--allow-unfree` also enables impure evaluation so Nixpkgs can read the unfree setting from the environment. See the [policy guide](https://nacreousdawn596.github.io/nixboost/configuration/#nix-evaluation-policy) before enabling either option.

## Documentation

The full documentation is published at **[nacreousdawn596.github.io/nixboost](https://nacreousdawn596.github.io/nixboost/)**.

| Guide | Contents |
| --- | --- |
| [Getting started](https://nacreousdawn596.github.io/nixboost/getting-started/) | Installation, requirements, first run |
| [Usage guide](https://nacreousdawn596.github.io/nixboost/guide/) | Common package-management workflows |
| [Command reference](https://nacreousdawn596.github.io/nixboost/commands/) | Flags, subcommands, examples |
| [Package sources](https://nacreousdawn596.github.io/nixboost/package-sources/) | nixpkgs, NUR, GitHub, flakes |
| [Configuration](https://nacreousdawn596.github.io/nixboost/configuration/) | TOML settings and environment variables |
| [System operations](https://nacreousdawn596.github.io/nixboost/system-operations/) | Generations, garbage collection, health |
| [Development](https://nacreousdawn596.github.io/nixboost/development/) | Architecture, build and test workflow |
| [Troubleshooting](https://nacreousdawn596.github.io/nixboost/troubleshooting/) | Common problems and recovery steps |

## Contributing

Contributions are welcome. Before opening a pull request, read [CONTRIBUTING.md](CONTRIBUTING.md) and the [contributor guide](https://nacreousdawn596.github.io/nixboost/contributing/).

In brief: keep Nix behavior explicit, preserve safe defaults, add tests for behavior changes, and explain user-facing changes in the documentation.

## License

NixBoost is distributed under the [GNU General Public License v3.0](LICENSE).

# Getting started

This page takes you from prerequisites to a first successful package operation.

## Requirements

- Nix installed and available in `PATH`.
- Nix flakes and the `nix-command` experimental feature enabled for flake-based installation and GitHub flake commands.
- A user profile that can be modified by `nix profile`.
- Network access for nixpkgs/NUR metadata and GitHub search.

NixBoost is primarily developed for NixOS/Linux. Some system utilities rely on Linux/systemd conventions and legacy profile tooling; consult [system operations](system-operations.md) before using those commands on another platform.

## Install NixBoost

### From the project flake

```bash
nix profile install github:NacreousDawn596/NixBoost
```

This installs the default package from the repository flake into your current user's profile.

### Build it yourself

The repository's `shell.nix` provides Cargo, rustc, pkg-config, and OpenSSL:

```bash
git clone https://github.com/NacreousDawn596/NixBoost.git
cd NixBoost
nix-shell
cargo build --release --locked
```

The resulting binary is:

```text
target/release/nixboost
```

Verify the binary:

```bash
./target/release/nixboost --version
./target/release/nixboost --help
```

## First-run workflow

```bash
# 1. Search package metadata in nixpkgs
nixboost -Ss firefox

# 2. Search NUR as well
nixboost -Ss --all-sources browser

# 3. Install one or more package names
nixboost -S firefox git

# 4. Inspect installed profile entries
nixboost -l

# 5. Read package metadata
nixboost info firefox
```

The short `-i` option is also available for package information:

```bash
nixboost -i firefox
```

## Preview before changing things

Use a dry run when you want to inspect what an operation intends to do:

```bash
nixboost -S firefox --dry-run
nixboost -R firefox --dry-run
nixboost --clean --dry-run
```

The garbage-collection preview is especially important because the actual `--clean` operation can delete old generations and unreachable store paths. Read [system operations](system-operations.md) before running it.

## Get help

```bash
nixboost --help
nixboost github --help
nixboost nix --help
nixboost generation --help
nixboost system --help
```

Continue with the [user guide](guide.md) or use the [command reference](commands.md).

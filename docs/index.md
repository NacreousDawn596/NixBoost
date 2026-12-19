# NixBoost documentation

NixBoost is a Rust command-line frontend for common Nix and NixOS workflows. It provides package discovery, profile operations, source-aware installation, and system utilities while leaving package evaluation and store operations to Nix.

<div class="grid cards" markdown>

-   :material-rocket-launch-outline: **Get started**

    Install NixBoost, check the prerequisites, and run your first command.

    [Installation guide](getting-started.md)

-   :material-package-variant-closed: **Manage packages**

    Search nixpkgs and NUR, install profile packages, and work with flakes.

    [Usage guide](guide.md)

-   :material-console: **Command reference**

    Browse flags, subcommands, and copy-ready examples.

    [All commands](commands.md)

-   :material-cog-outline: **Configure behavior**

    Review caching, output, and Nix evaluation policies.

    [Configuration](configuration.md)

</div>

## Start here

```bash
# Search nixpkgs
nixboost -Ss firefox

# Search nixpkgs and NUR together
nixboost -Ss --all-sources browser

# Install into the current user's Nix profile
nixboost -S firefox

# Inspect profile entries
nixboost -l
```

## How NixBoost works

NixBoost orchestrates Nix commands; it does not maintain a separate package database or replace NixOS declarative configuration.

- Bare package names use nixpkgs first.
- If installation from nixpkgs fails, NixBoost checks NUR.
- If a plain name is not found through those routes, NixBoost can search GitHub and display candidate repositories.
- Explicit flake installables are passed to Nix without converting them into nixpkgs attributes.
- Unfree packages and impure evaluation remain opt-in.

## Project links

- [Source repository](https://github.com/NacreousDawn596/NixBoost)
- [Issue tracker](https://github.com/NacreousDawn596/NixBoost/issues)
- [Contribution guidelines](contributing.md)
- [Troubleshooting](troubleshooting.md)

!!! warning "Profile management is not system configuration"
    The `-S` and `-R` commands operate on the current user's Nix profile. They do not edit `configuration.nix`, `flake.nix`, or rebuild a NixOS system. Use your system configuration for reproducible system-wide packages.

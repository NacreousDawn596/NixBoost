# Package sources and resolution

NixBoost works with nixpkgs, the Nix User Repository (NUR), GitHub repository discovery, and explicit Nix installables.

## nixpkgs

A plain package name is treated as a nixpkgs attribute:

```bash
nixboost -Ss firefox
nixboost -S firefox
```

Search uses the installed Nix CLI and nixpkgs flake reference. Search results are cached for a short period when caching is enabled.

## NUR

Search NUR directly:

```bash
nixboost -A package-name
```

During a plain-name installation, NixBoost checks NUR when nixpkgs installation fails. NUR package metadata is based on the NUR search index, which must be downloaded or loaded from the local cache.

NUR is community-maintained. Review the package repository and source before installing software from it.

## GitHub discovery

Search public GitHub repositories:

```bash
nixboost github search 'terminal file manager'
```

A GitHub search result contains repository metadata such as its name, description, language, stars, and update date. Search does not establish that a repository contains a flake, that the flake builds on your system, or that a particular output exists.

When a plain package name fails in nixpkgs and NUR, NixBoost can run a GitHub search and print candidate repositories with a suggested install command. This is discovery only; it does not automatically install the candidates.

An optional `GITHUB_TOKEN` or `GH_TOKEN` environment variable can be used to authenticate API requests and improve the available GitHub search rate limit. Do not commit tokens to the repository or put them in shell history.

## GitHub flakes

Use the helper when you know the repository:

```bash
nixboost github install owner/repo
nixboost github install owner/repo \
  --attribute packages.x86_64-linux.default
```

You may also pass an explicit installable:

```bash
nixboost -S 'github:owner/repo#packages.x86_64-linux.default'
```

Use the attribute that the flake actually exports. Common package outputs are under `packages.<system>.<name>`, but repositories can expose other output types or only a default package.

## Explicit references are preserved

NixBoost does not turn an explicit flake reference into a nixpkgs attribute. Examples include:

- `github:owner/repo#app`
- `git+https://example.org/project?ref=main#package`
- `./path/to/flake`
- `/absolute/path/to/flake`

Quote references in your shell when they contain characters such as `#`, `?`, or `&`.

## Recommended review before installation

Before installing from NUR or GitHub, check:

1. Who maintains the source repository?
2. Does it contain a `flake.nix` and a documented output?
3. Does the flake support your system architecture?
4. Are its inputs pinned or otherwise understandable?
5. Does the source require unfree or impure evaluation?
6. Are you comfortable running the package and trusting its build inputs?

Nix reproducibility does not make an unfamiliar source trustworthy by itself.

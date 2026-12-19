# Contributing

NixBoost welcomes focused contributions to the Rust CLI, package-source integrations, system utilities, tests, and documentation.

Read the repository's [contribution guidelines](https://github.com/NacreousDawn596/NixBoost/blob/master/CONTRIBUTING.md) before opening a pull request.

## A good contribution

- Starts with a specific user problem or bug.
- Keeps Nix as the source of truth.
- Preserves explicit flake references and user intent.
- Keeps unfree packages and impure evaluation opt-in.
- Handles process failures and cache invalidation.
- Includes tests and documentation for user-visible behavior.

## Development checks

```bash
cargo test --locked
cargo clippy --all-targets --locked
mkdocs build --strict
```

For Rust formatting, format the files you changed. The current CI gate checks formatting on the GitHub integration module and tests/clippy across the crate.

## Pull requests

Target `master`. Include:

1. The problem and motivation.
2. The implementation approach.
3. Commands or screenshots that demonstrate user-visible changes, where useful.
4. Test results.
5. Compatibility and migration notes, if any.

See [CONTRIBUTING.md](https://github.com/NacreousDawn596/NixBoost/blob/master/CONTRIBUTING.md) for the full checklist.

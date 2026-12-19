# System operations

NixBoost includes helpers for profile generations, garbage collection, Nix store checks, and system diagnostics. These commands operate through existing Nix and system tools.

## Understand the target profile

The package commands `-S`, `-R`, and `-l` operate on the current user's Nix profile. Generation helpers currently use `nix-env` generation commands and the traditional default profile paths. They are not a replacement for rebuilding a declarative NixOS system.

## Generations

List recent generations:

```bash
nixboost generation list
nixboost generation list --limit 10
```

Compare two generation closures:

```bash
nixboost generation diff 10 15
```

Roll back to the previous generation, or select a generation explicitly:

```bash
nixboost generation rollback
nixboost generation rollback 10
```

Delete older generations while keeping a chosen number:

```bash
nixboost generation delete --keep 5
```

Generation deletion removes rollback options for the deleted generations. Check the list before deleting anything.

## Garbage collection

Start with a preview:

```bash
nixboost --clean --dry-run
```

The preview reports store paths marked as dead and an estimated size. Review what would be removed before running collection.

Run the top-level operation only when you are comfortable with the consequences:

```bash
nixboost --clean
```

The top-level `--clean` operation invokes `nix-collect-garbage -d`. This can delete old generations and collect unreachable store paths.

The subcommand form also provides generation retention:

```bash
# Preview paths eligible for collection
nixboost system gc --dry-run

# Keep the last three generations before collection
nixboost system gc --keep-generations 3
```

A garbage-collection preview is informational. It does not guarantee an exact byte-for-byte prediction of the final disk space reclaimed.

## Health and store checks

```bash
nixboost --health
nixboost system health
nixboost system verify
```

The health check inspects available systemd failure information, Nix store verification output, daemon availability, and disk usage. Store verification can take time on a large store.

## Store optimization and disk usage

```bash
nixboost system optimize
nixboost system disk-usage
```

Optimization invokes `nix-store --optimise`. Disk usage invokes `nix path-info` for the current system closure.

## News and history

```bash
nixboost --news
nixboost --history
```

## Operational checklist

Before any cleanup or rollback:

1. Confirm which profile and generation commands apply to your machine.
2. List generations and identify the current generation.
3. Preview garbage collection.
4. Keep a generation you may need for rollback.
5. Avoid running destructive commands as root unless the operation explicitly requires it.

For declarative NixOS packages and system changes, make the change in your NixOS configuration and use your usual rebuild workflow.

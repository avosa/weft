# Changelog

Weft is pre-release and unversioned. Entries land under Unreleased until the first version is
cut, which happens when the first application adopts Weft.

## Unreleased

### Added

- Diagnostics shared by every surface: byte spans, a line table, the error-code registry and the
  renderer that quotes the line and names the fix.
- `weft.config` and `weft.lock`: toolchain profiles, the reference platform, output paths,
  automatic version detection from `Package.swift`, Gradle version catalogs and `package.json`,
  and a digest that notices when a lock has gone stale.
- The compatibility policy as a table: the current stable toolchain and the previous major, with
  bounds compared at the precision they are written with.
- `weft explain` and `weft doctor`.
- The Weft IR: five width classes with no gap between them, responsive values that inherit from
  the next smaller class, the type system, a closed expression grammar with binding resolution,
  the view tree with ten primitives, the component signature, light and dark on every value that
  needs it, and a versioned envelope with a migration chain.
- Design tokens in the DTCG 2025.10 format: groups with inherited types, aliases with cycle
  detection, composite text styles, and every spelling of a colour, a length and a duration.
- Token layers, so a dark file and a per-width file are declared once in `weft.config`, and a
  colour that is the same in light and dark is reported.
- `examples/tokens`, a working token set in all three layers.
- The toolchain: the Rust version pinned in one file, fetched by the digest the release channel
  publishes, installed either into a Nix shell or into a project-local prefix by one command on a
  machine with neither Rust nor Nix.
- Git hooks running the gate, a commit-message check, and a shell-script check.

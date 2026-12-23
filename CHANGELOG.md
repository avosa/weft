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

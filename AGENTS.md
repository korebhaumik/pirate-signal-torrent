# Working on Pirate Signal Torrent

A standalone Rust torrent client for macOS and Windows. Preserve its UI, keyboard behavior,
accessibility, and torrent and session semantics unless the task changes them. User
instructions take precedence over this file.

Read before editing:

- [ARCHITECTURE.md](ARCHITECTURE.md): modules, threads, data flow, and saved files.
- [DESIGN.md](DESIGN.md): required for any visible change.
- The relevant source and tests.

Update these files in the same change when you alter what they describe.

## Code

- Dependencies point from UI, engine, and search toward `model` and `config`, never back
  into the UI.
- UI code sends commands and reads immutable snapshots. It must not own torrent handles or
  hold engine locks while rendering.
- `player/media.rs` owns every FFmpeg pointer. Keep FFmpeg LGPL-only and limited to the
  loopback HTTP protocol.
- Reuse the controls in `design.rs` instead of creating a competing visual system.
- Use small concrete functions and types with clear owners. Split modules by responsibility
  when they become hard to navigate. Avoid speculative frameworks, generic wrappers, and
  global mutable services.
- Restrict visibility to the narrowest scope that works. Comments explain invariants or
  non-obvious decisions.
- Keep application runtime code in Rust. `scripts/make-icon.swift` only generates build assets.

## Behavior and data contracts

- Keep network, torrent work, and response parsing off the UI thread. Bound network
  responses, timeouts, concurrency, and caches. Reuse clients and compiled regexes.
- Cancel obsolete searches and discard stale responses. Do not clone the entire library or
  file list on each frame.
- Keep saved JSON fields compatible, including serde defaults. Write atomically, preserve
  unreadable originals, and retain per-torrent destinations and metadata.
- Paused torrents, restart recovery, multi-file parent folders, legacy session import, and
  removal with or without files are supported contracts, not dead code.
- Delete only files belonging to the selected torrent, and only when explicitly requested.
- Return actionable errors for external data, I/O, and networking. Do not introduce
  `unwrap` or `expect` on these paths. An expectation for a literal regex or static invariant
  must explain that invariant. Never report success for a failed write.
- Preserve native file picking, text clipboard, file opening and reveal, shortcuts, both
  themes, small-window scrolling, accessible labels, and disabled controls. Do not remove
  font fallbacks or accessibility to reduce binary size.

## Dependencies and builds

- Prefer the standard library and existing crates. Add a dependency only for a concrete need,
  enable only required features, and commit `Cargo.lock`. Do not upgrade unrelated ones.
- Inspect `cargo tree -e features` before claiming a feature is removed. Transitive crates
  may still enable it.
- The icon embedded in the binary and the bundle icon must match.
- For build changes, measure optimized executable and ZIP sizes before and after with the
  same toolchain, architecture, and a clean bundle. Report size savings separately from
  unmeasured performance claims. Keep panic cleanup.
- Build outputs, local tools, test sessions, logs, and downloads stay ignored.

## Verify

Run from the repository root. The wrapper uses `.tools/` if it is installed.

```sh
./scripts/cargo.sh fmt --all -- --check
./scripts/cargo.sh clippy --locked --offline --all-targets -- -D warnings
./scripts/cargo.sh test --locked --offline -- --test-threads=1
./scripts/build-macos.sh release
```

- Omit `--offline` when dependencies must first be fetched. On Windows, use the commands in
  [docs/windows.md](docs/windows.md).
- Engine tests need local TCP access. Sandbox network failures are not evidence of a product
  regression.
- Add focused tests for changed behavior and new risks. Avoid tests that repeat the
  implementation.
- **Search changes:** also run the
  [HTTP fixtures](postman/simulations/discovery.context.md), including provider failures and
  malformed input.
- **UI changes:** inspect the affected views at normal and minimum window size, in both themes
  when relevant.
- Never use real downloads or the production data folder in tests. Run the app with an
  isolated session, and do not interrupt one the user is using:

  ```sh
  TORRENT_DATA_DIR="$(mktemp -d)" ./scripts/cargo.sh run
  ```

  Then set a temporary download folder in Preferences before adding a torrent.
  `TORRENT_DATA_DIR` does not isolate downloads.

## Hand off

- Work on a feature branch. Do not commit or push directly to `main`.
- Review the diff for unrelated changes and secrets. Document measured results and limitations.
- Push the branch when authorized. Never force-push, merge to `main`, publish a release, or
  modify user data as an incidental cleanup step.

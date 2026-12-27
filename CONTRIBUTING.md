# Contributing

Thank you for helping. The most useful things right now are testing on Windows and Linux, and made-up screenshots that SnipCensor gets wrong.

## The one rule

**No real data.** Not in issues, tests, fixtures or commit messages. Use `example.com`, documentation IP ranges such as `203.0.113.0/24`, and invented tokens put together from parts.

## Setup

Rust 1.95 or newer, Node.js 22 or newer, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```sh
cd apps/desktop
npm ci
npx tauri dev
```

## Checks

These also run in CI.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --release
./scripts/check-no-network.sh
(cd apps/desktop && npm test && npm run build)
```

If you change a detector or the OCR code, also run the benchmark and mention the result in the pull request:

```sh
cargo run --release -p snipcensor-ocr --example benchmark
cargo run --release -p snipcensor-ocr --example benchmark -- --holdout
```

Do not tune rules on `fixtures/holdout`. If one of its images leads to a fix, move it to `scenes.mjs` and write a new one.

## Good to know

- [docs/architecture.md](docs/architecture.md) explains the structure, [docs/detectors.md](docs/detectors.md) how to add a detector.
- Interface texts are in `apps/desktop/src/i18n.ts`. The build fails if a language misses a key.
- Say "no configured matches detected", never "safe" or "no sensitive information".
- After changing dependencies, run `node scripts/third-party.mjs`.
- New network access, telemetry or an online service will not be accepted.

By contributing you agree that your work is published under the [MIT licence](LICENSE).

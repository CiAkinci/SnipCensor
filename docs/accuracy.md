# Accuracy and speed

These numbers describe a small set of generated screenshots. They are useful for noticing when a change makes things worse. They are not an estimate for your screenshots.

## Method

`scripts/fixtures` renders web pages with made-up values in Chrome and records the exact position of every value. A value counts as covered when at least 97% of its area is under a suggested mask. An extra box is a suggestion that touches no labelled value.

- **Development set**, `fixtures/synthetic`: 19 images, 78 values. Rules and OCR settings were tuned on these.
- **Held-out set**, `fixtures/holdout`: 10 images, 34 values, with other fonts, themes and values. Not used for tuning.

## Results

Version 0.1.0, Apple M1 with 16 GB, while other programs were running.

| | Covered | Extra boxes | Median scan | Slowest |
| --- | --- | --- | --- | --- |
| Development | 77 of 78 | 0 | 0.8 s | 1.3 s |
| Held-out | 34 of 34 | 0 | 0.6 s | 0.9 s |

The one miss is an email address in `solarized-yaml`: thin Courier text in grey on cream, where all three passes lose the `@`.

The held-out result needs context. The first version of that set scored 25 of 27 with one extra box. The images behind those mistakes moved to the development set, the rules were improved, and new images took their place. `wifi-note` and `wrapped-light` moved later, because they led to fixes in the second scan. The same rule applies to every later change, so a perfect held-out score mostly says that the set should grow.

All 29 images were also redacted with the CLI. Neither the built-in second scan nor a separate `snipcensor scan --fail-on-match` on the results found anything. That does not contradict the miss above: the second scan cannot see what the rules cannot see.

## Run it yourself

```sh
cargo run --release -p snipcensor-ocr --example benchmark
cargo run --release -p snipcensor-ocr --example benchmark -- --holdout
```

Add `--text` and a scene name to see what the engine read. This works on the synthetic images only.

# Detectors

Each category can be switched on or off. The preset **Everything** is the default.

![Settings with four presets and a switch for each category](media/settings-dark.png)

| Category | How it matches | Known gaps |
| --- | --- | --- |
| API keys and tokens | Prefixes of GitHub, GitLab, AWS, Google, Slack, Stripe, OpenAI, Anthropic, npm, PyPI, Hugging Face, SendGrid and DigitalOcean tokens, JWTs, PEM private keys | Keys without a known prefix fall to the next two rows |
| Passwords and secrets | The value after words such as `password`, `secret`, `token`, `api_key`, `parola`, `şifre`, and logins in URLs | Words in other languages. A value far from its label |
| Long random strings | 24 or more characters that do not look like words | Shorter strings. Can cover a hash that is not secret |
| Email addresses | `name@domain`, with common OCR mistakes | Addresses whose `@` was lost and that have no label |
| Phone numbers | Numbers with `+`, or valid in the selected regions (US, GB, TR and DE by default) | Local numbers from other regions until you add them |
| Card numbers | 12 to 19 digits with a valid Luhn checksum | Partly hidden numbers |
| IBANs | Country length and checksum | One misread character breaks the checksum |
| IP addresses | IPv4 and IPv6, except loopback. Skipped after words like "version" | A version number with four parts and no such word is covered |
| Internal host names | Names ending in `.internal`, `.local`, `.corp`, `.lan` and similar | Your own internal domains. Add them as a pattern |
| User names in paths | `/Users/name`, `/home/name`, `C:\Users\name` | Other locations |
| Your own terms | Words, and regular expressions up to 256 characters | |

Values that are clearly placeholders, such as `null` or `${DB_PASSWORD}`, are left alone.

## Things to know

- A value that wraps over several lines is one suggestion with several boxes.
- "Check this one" marks matches that may be harmless. They are covered by default. It is cheaper to uncover one than to miss one.
- If you shrink a mask, the second scan warns only if what remains still looks like a match. Half an email address may not.

## Adding a detector

1. Write a test in `crates/core/tests/detectors.rs` with a made-up value, and one with similar text that must not match.
2. Add the rule in `crates/core/src/detect.rs`. Allow for the usual OCR mistakes: extra spaces, lost dots, `0` and `O`.
3. Add the value to a scene in `scripts/fixtures/scenes.mjs` and run `node scripts/fixtures/generate.mjs <scene>`.
4. Run `cargo run --release -p snipcensor-ocr --example benchmark` and check that nothing else changed.

Build token-shaped examples from parts, as `scenes.mjs` does, so that secret scanners do not flag the repository.

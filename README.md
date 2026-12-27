<p align="center"><img src="assets/logo.svg" alt="SnipCensor logo" width="96"></p>
<h1 align="center">SnipCensor</h1>
<p align="center"><b>Take screenshots. Not risks.</b><br>
SnipCensor finds API keys, passwords and personal data in your screenshots and covers them before you share. It runs entirely on your computer.</p>
<p align="center"><a href="#install">Install</a> · <a href="#what-it-finds">What it finds</a> · <a href="#privacy">Privacy</a> · <a href="#limits">Limits</a> · <a href="README.tr.md">Türkçe</a></p>

<p align="center"><img src="docs/media/demo.gif" alt="SnipCensor scans a dashboard screenshot, covers three API keys, a password, two email addresses, a phone number and an IP address, and copies the result" width="860"></p>
<p align="center"><sub>Recorded in the real app. Every name and address in this repository is made up. So are the keys, except the example pair from the AWS documentation.</sub></p>

## Before and after

![A terminal showing an .env file with readable secrets on the left, and the same file with every secret covered on the right](docs/media/before-after.png)

Variable names stay readable, so the screenshot is still useful in a bug report. Only the values are covered.

## Why

You paste a screenshot into an issue, a chat or a slide. In the corner there is a token, a customer's phone number or an internal host. Cropping and blurring by hand works until the day you miss one.

- **It suggests, you decide.** Every match is a box you can switch off, resize or delete. Drag to cover anything else.
- **It checks its own work.** The finished image is scanned a second time. If something can still be read, SnipCensor tells you before the image reaches your clipboard.
- **Masks are solid.** Pixels are overwritten in a new PNG without metadata. There is no blur or pixelation to reverse, and no hidden layer to remove.
- **It works offline.** The text recognition model is part of the app. There is no account, server or telemetry.

<p align="center"><img src="docs/media/leftover-dark.png" alt="A mask was made too small. SnipCensor frames the readable rest of the email address in red and says that one item can still be read, with buttons to cover it, continue anyway or go back" width="860"><br>
<sub>This mask was made too small. The second scan noticed.</sub></p>

<table><tr>
<td width="50%"><img src="docs/media/outlines-dark.png" alt="Review screen in outline mode, with each match framed so the text can be checked"><br><sub>Outline mode shows what each box covers</sub></td>
<td width="50%"><img src="docs/media/review-light-tr.png" alt="The same review screen in the light theme and in Turkish"><br><sub>Light theme and Turkish interface</sub></td>
</tr></table>

## Install

There is no signed release yet, so build it from source. You need [Rust](https://rustup.rs) 1.95 or newer, Node.js 22 or newer, and on macOS the Xcode command line tools.

```sh
git clone https://github.com/CiAkinci/SnipCensor.git
cd SnipCensor/apps/desktop
npm ci
npx tauri build
```

The app is written to `target/release/bundle` in the repository folder. Open it and choose **Try it with a sample**.

| | macOS (Apple silicon) | Windows | Linux |
| --- | --- | --- | --- |
| Status | **Used and tested** (macOS 27.2) | Builds and passes the automated tests, app not run yet | Builds and passes the automated tests, app not run yet |
| Paste, review, draw masks, copy | Yes | Untested | Untested |
| Private capture | Yes, [not yet from an installed app](docs/platforms.md) | Not implemented | Not implemented |
| Watch a screenshot folder | Yes, opt-in | Untested | Untested |
| Watch clipboard images | Yes, opt-in | Untested | Not available |

Running it on Windows or Linux and telling us what happened is the most useful contribution right now. Details are in [docs/platforms.md](docs/platforms.md).

## Use it

**Private capture** is the safest way. Press <kbd>⌘</kbd><kbd>⇧</kbd><kbd>9</kbd> and select an area. The screenshot opens in SnipCensor instead of going to your clipboard or screenshot folder. Do not hold Control while selecting: macOS then puts the uncovered image on the clipboard. macOS asks for the screen recording permission the first time.

**Bring your own screenshot.** Drop, paste or open a PNG or JPEG. The original file is never changed.

**Watch mode** is off until you turn it on. SnipCensor can then notify you when a new screenshot lands in a folder you chose, or when you copy an image. Automatic copying is a separate switch and only acts when the scan was confident, something was found and the second scan was clean.

### Command line

The same engine works in scripts and CI, for example to stop a screenshot with a key in it from reaching your documentation.

```sh
cargo install --git https://github.com/CiAkinci/SnipCensor snipcensor-cli
```

![Terminal output: seven matches are covered, scanning the original exits with code 3 and scanning the clean copy exits with 0](docs/media/cli.svg)

The recognised text is never printed. `redact` needs `--no-review`, because in a script nobody looks at the result.

## What it finds

| Category | Examples |
| --- | --- |
| API keys and tokens | GitHub, GitLab, AWS, Google, Slack, Stripe, OpenAI, Anthropic, npm, PyPI, Hugging Face, SendGrid, DigitalOcean, JWT, private key blocks |
| Passwords and secrets | `password=`, `client_secret:`, `Authorization:`, logins inside URLs, also `parola` and `şifre` |
| Contact details | Email addresses, phone numbers |
| Payment details | Card numbers (Luhn check), IBANs (length and checksum) |
| Infrastructure | IPv4, IPv6, internal host names, user names in paths |
| Your own rules | Words, names and regular expressions |

Presets for developers, support teams and personal use switch groups of these on and off. Rules can be exported and shared; your private word list is left out of the export. More in [docs/detectors.md](docs/detectors.md).

## How it works

![Screenshot, read the text, match rules, you review, burn masks, scan again. If something is still readable it goes back to review, otherwise you copy or save](docs/media/pipeline.svg)

Text recognition misreads characters, so the rules expect that: a lost `@`, an `=` that became a dash, a token wrapped over three lines. Reading each image up to three times at different sizes and with inverted colours catches much of what a single pass misses.

The core is a Rust library without any user interface, shared by the [Tauri](https://tauri.app) app and the command line tool. See [docs/architecture.md](docs/architecture.md).

## Privacy

- Images and recognised text are held in memory and dropped when you close the image. On macOS, a private capture passes through a temporary folder that only your user can open, and is deleted as soon as it has been read.
- Settings on disk contain your rules and switches. They never contain images or recognised text.
- No HTTP, TLS or telemetry library is part of the desktop builds. [A script](scripts/check-no-network.sh) checks this, and you can run the CLI with networking blocked.
- Keys are never tested against a service to see if they are real.

The full threat model is in [docs/privacy.md](docs/privacy.md).

## Limits

**SnipCensor lowers the risk. It does not replace looking at the picture.** "No configured matches detected" means exactly that, not that the image is safe.

- It reads Latin text. Handwriting, very small text, unusual fonts and other scripts are often missed.
- It does not recognise faces, signatures, QR codes or bar codes. Cover those by hand.
- The second scan uses the same rules, so it cannot find a kind of secret the first scan does not know.
- On our synthetic test images it covered 77 of 78 labelled values in the set used for development, and 34 of 34 in a set kept apart from tuning. These sets are small and artificial. Your screenshots will differ. Method and misses are in [docs/accuracy.md](docs/accuracy.md).

## Roadmap

- [ ] Test and fix Windows and Linux, then add private capture there
- [ ] Signed and notarised macOS release, Homebrew cask
- [ ] QR code and bar code detection
- [ ] Faster scans with the system text recognition where it is reliable
- [ ] A pre-commit hook and a GitHub Action for documentation images
- [ ] More interface languages

## Contributing

Bug reports with a **made-up** screenshot that shows the problem are gold. Never attach a real one. [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup and how to add a detector, [SECURITY.md](SECURITY.md) how to report something that could expose data.

## Licence

[MIT](LICENSE), by Cihan AKINCI. The bundled text recognition models come from [ocrs](https://github.com/robertknight/ocrs) by Robert Knight and are licensed under CC BY-SA 4.0. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

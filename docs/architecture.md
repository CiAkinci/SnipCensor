# Architecture

```
crates/core      image decoding, detectors, merging, masks, PNG output, second scan
crates/ocr       text recognition with bundled models (ocrs, rten)
crates/platform  private capture, clipboard, folder watcher
crates/cli       the snipcensor command
apps/desktop     Tauri 2 app: Rust commands and tray, React window
fixtures         synthetic screenshots with labelled values
```

`core` knows nothing about windows, clipboards or a specific OCR engine. An engine implements the `OcrEngine` trait and returns characters with positions, in one or more passes over the same image.

## From image to result

1. `ImageFrame::decode` accepts PNG and JPEG up to 64 MB and 70 megapixels, applies the EXIF rotation and drops everything but pixels.
2. The engine reads the image as it is, then resampled so that text is about 17 px high, then at 23 px with inverted colours.
3. The detectors run on every pass. Matches become padded rectangles, and rectangles for the same value are merged. A value needs to be legible in only one pass.
4. The user reviews. The window receives positions and categories, never the recognised text.
5. `redact` overwrites pixels in a copy, and `encode_png` writes a new file with pixels only.
6. `verify` runs steps 2 and 3 on the result and reports every match that is not at least 85% under a mask.

## Decisions

**One bundled OCR engine.** Apple's Vision framework was the first choice on macOS. On the development machine it failed inside a system model after more than a minute, so it is not used. The bundled engine gives the same result on every platform and keeps the app offline. The trait leaves room for system engines later.

**Rules instead of a language model.** A rule can be read, tested and explained. It also runs in milliseconds, so the time goes to reading the image.

**Rules that expect OCR mistakes.** `KEY-value` instead of `KEY=value`, `198.51100.23`, or a space inside an address are normal input here. Each tolerance has a test with the counterexample it must not match.

**Our own label is recognised by pixels.** After redaction a picture may say `Password: SECRET`. The scanner skips that only if the box is, pixel for pixel, the mask that SnipCensor draws. Text alone never excuses a match.

**A failed scan is not a clean scan.** Timeouts, errors, low confidence and "no text" are shown as such and block automatic copying.

**The window has almost no rights.** It cannot open files, reach the network or read the clipboard by itself. Everything goes through the commands in `commands.rs`, and file paths come only from system dialogs.

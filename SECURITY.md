# Security policy

SnipCensor handles pictures that may contain secrets, so reports are taken seriously even when the effect looks small.

## Please report

- A mask that does not fully cover a value, or a covered value that can be recovered from the output
- Recognised text or image data in a log, a setting, a notification or a temporary file
- A scan that failed but was presented as clean
- The original image reaching the clipboard or a folder during a private capture
- Any network traffic

A secret type that is not detected is a normal bug. Please open an issue for it.

## How

Use **Report a vulnerability** on the Security tab of this repository. Do not open a public issue.

**Never send a real screenshot, key or customer record.** Rebuild the problem with made-up data. `scripts/fixtures/scenes.mjs` shows how to generate a synthetic image. If you cannot reproduce it that way, describe the layout, font, size and colours in words.

Please include the version or commit, your operating system, and the steps.

This is a project by one person. You can expect an answer within a week, but not around the clock. Only the latest version receives fixes.

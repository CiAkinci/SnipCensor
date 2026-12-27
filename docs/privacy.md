# Privacy and threat model

## What SnipCensor protects against

Sharing a secret or personal detail by accident because it was somewhere in a screenshot.

## What it does not protect against

- Malware or another person with access to your account. They can read your screen anyway.
- Copies that already exist: a screenshot in your folder, a clipboard manager's history, a cloud backup. Private capture avoids creating these copies in the first place, unless you hold Control while selecting. macOS then puts the uncovered image on the clipboard and SnipCensor receives nothing.
- Secrets that the rules do not know or the OCR cannot read. See [detectors](detectors.md) and [accuracy](accuracy.md).
- Context. A covered name can still be guessed from the rest of the picture. The size of a mask gives a hint about the length of the value.

If a real key was visible to others, replace the key. Covering it afterwards does not help.

## Where data goes

| Data | Where | How long |
| --- | --- | --- |
| Image and recognised text | Memory of the SnipCensor process | Until you close the image or quit |
| Private capture on macOS | Temporary folder with access for your user only (mode 0700) | Deleted right after it is read |
| Redacted image | Your clipboard, or the file you chose | Up to you |
| Settings: categories, your words and patterns, watched folders | One JSON file, readable by your user only | Until you change or delete it |
| Notifications | System notification centre | Counts only, for example "4 suggested redactions" |

Memory is freed but not wiped, and the operating system may write memory to swap. If the app is killed during a private capture, the temporary folder can stay behind until the system cleans it up.

## Network

The app has no feature that uses the network. `scripts/check-no-network.sh` fails if an HTTP, TLS or telemetry crate becomes part of a desktop build. The window's content policy blocks remote content. To see for yourself on macOS:

```sh
sandbox-exec -p '(version 1)(allow default)(deny network*)' snipcensor scan picture.png
```

## Watching

Folder and clipboard watching are off until you turn them on.

- Only new files in the folders you picked are opened. Existing files, hidden files and symbolic links are ignored.
- While clipboard watching is off or paused, SnipCensor reads the clipboard's change counter and nothing else.
- Automatic copying replaces the clipboard only if it still holds the image that was scanned. If you copied something else in the meantime, that stays.
- Images that SnipCensor writes itself are not scanned again.

## Reporting a problem

See [SECURITY.md](../SECURITY.md). Please never send a real screenshot.

#!/bin/sh
# Fail if an HTTP, TLS or telemetry crate becomes part of a desktop build.
# (Tauri itself pulls in an HTTP client for Android and iOS only.)
set -eu
cd "$(dirname "$0")/.."
bad='reqwest|hyper|hyper-util|ureq|curl|isahc|surf|attohttpc|minreq|tungstenite|rustls|native-tls|openssl|sentry.*|opentelemetry.*|tauri-plugin-(http|updater|websocket|upload)'
status=0
for t in aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  found=$(cargo tree --workspace --locked --edges normal --target "$t" --prefix none --format '{p}' |
    awk '{print $1}' | sort -u | grep -Ex "$bad" || true)
  if [ -n "$found" ]; then
    echo "$t: network-capable crates found:"; echo "$found"; status=1
  else
    echo "$t: no HTTP, TLS or telemetry crates"
  fi
done
exit $status

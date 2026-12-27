# Third-party notices

SnipCensor's own code, design and logo are under the [MIT licence](LICENSE).
The parts below come from others and keep their own licences.

## OCR models (CC BY-SA 4.0)

`crates/ocr/models/*.onnx` are the unmodified pre-trained models of
[ocrs](https://github.com/robertknight/ocrs) by Robert Knight, licensed under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). They are
compiled into the app and the command line tool. If you distribute a changed
version of the models, that version has to stay under the same licence.
Checksums are in [crates/ocr/models/README.md](crates/ocr/models/README.md).

## MPL-2.0 crates

- [cssparser 0.38.0](https://github.com/servo/rust-cssparser)
- [cssparser-macros 0.7.1](https://github.com/servo/rust-cssparser)
- [dtoa-short 0.3.5](https://github.com/upsuper/dtoa-short)
- [option-ext 0.2.0](https://github.com/soc/option-ext.git)
- [selectors 0.41.0](https://github.com/servo/stylo)

They are used unmodified. Their source code is available at the links above.

## JavaScript packages in the app window

| Package | Licence |
| --- | --- |
| [@tauri-apps/api 2.13.0](https://www.npmjs.com/package/@tauri-apps/api) | Apache-2.0 OR MIT |
| [react 19.3.1](https://www.npmjs.com/package/react) | MIT |
| [react-dom 19.3.1](https://www.npmjs.com/package/react-dom) | MIT |
| [scheduler 0.28.0](https://www.npmjs.com/package/scheduler) | MIT |

## Rust crates

Everything that is compiled into a desktop build on macOS, Windows or Linux.
"OR" means the licence can be chosen. The full texts are in each repository.

| Crate | Licence |
| --- | --- |
| [adler2 2.0.1](https://github.com/oyvindln/adler2) | 0BSD OR MIT OR Apache-2.0 |
| [aho-corasick 1.1.5](https://github.com/BurntSushi/aho-corasick) | Unlicense OR MIT |
| [alloc-no-stdlib 3.0.0](https://github.com/dropbox/rust-alloc-no-stdlib) | BSD-3-Clause |
| [alloc-stdlib 0.3.0](https://github.com/dropbox/rust-alloc-no-stdlib) | BSD-3-Clause |
| [anstream 1.0.1](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [anstyle 1.0.15](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [anstyle-parse 1.0.1](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [anstyle-query 1.1.6](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [anstyle-wincon 3.0.12](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [anyhow 1.0.105](https://github.com/dtolnay/anyhow) | MIT OR Apache-2.0 |
| [arboard 3.7.0](https://github.com/1Password/arboard) | MIT OR Apache-2.0 |
| [async-broadcast 0.7.2](https://github.com/smol-rs/async-broadcast) | MIT OR Apache-2.0 |
| [async-channel 2.5.0](https://github.com/smol-rs/async-channel) | Apache-2.0 OR MIT |
| [async-executor 1.14.1](https://github.com/smol-rs/async-executor) | Apache-2.0 OR MIT |
| [async-io 2.7.0](https://github.com/smol-rs/async-io) | Apache-2.0 OR MIT |
| [async-lock 3.5.0](https://github.com/smol-rs/async-lock) | Apache-2.0 OR MIT |
| [async-process 2.6.0](https://github.com/smol-rs/async-process) | Apache-2.0 OR MIT |
| [async-recursion 1.2.0](https://github.com/dcchut/async-recursion) | MIT OR Apache-2.0 |
| [async-signal 0.2.15](https://github.com/smol-rs/async-signal) | Apache-2.0 OR MIT |
| [async-task 4.8.0](https://github.com/smol-rs/async-task) | Apache-2.0 OR MIT |
| [async-trait 0.1.95](https://github.com/dtolnay/async-trait) | MIT OR Apache-2.0 |
| [atk 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [atk-sys 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [atomic-waker 1.1.2](https://github.com/smol-rs/atomic-waker) | Apache-2.0 OR MIT |
| [auto-launch 0.6.1](https://github.com/zzzgydi/auto-launch.git) | MIT |
| [base64 0.21.7](https://github.com/marshallpierce/rust-base64) | MIT OR Apache-2.0 |
| [base64 0.23.1](https://github.com/marshallpierce/rust-base64) | MIT OR Apache-2.0 |
| [bit-set 0.11.1](https://github.com/contain-rs/bit-vec) | Apache-2.0 OR MIT |
| [bit-vec 0.10.2](https://github.com/contain-rs/bit-vec) | Apache-2.0 OR MIT |
| [bitflags 2.13.2](https://github.com/bitflags/bitflags) | MIT OR Apache-2.0 |
| [block-buffer 0.12.3](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 |
| [block2 0.6.2](https://github.com/madsmtm/objc2) | MIT |
| [blocking 1.7.0](https://github.com/smol-rs/blocking) | Apache-2.0 OR MIT |
| [brotli 9.1.6](https://github.com/dropbox/rust-brotli) | BSD-3-Clause AND MIT |
| [brotli-decompressor 6.4.2](https://github.com/dropbox/rust-brotli-decompressor) | BSD-3-Clause/MIT |
| [bytemuck 1.25.2](https://github.com/Lokathor/bytemuck) | Zlib OR Apache-2.0 OR MIT |
| [byteorder 1.5.1](https://github.com/BurntSushi/byteorder) | Unlicense OR MIT |
| [byteorder-lite 0.1.0](https://github.com/image-rs/byteorder-lite) | Unlicense OR MIT |
| [bytes 1.12.2](https://github.com/tokio-rs/bytes) | MIT |
| [cairo-rs 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [cairo-sys-rs 0.22.9](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [camino 1.2.6](https://github.com/camino-rs/camino) | MIT OR Apache-2.0 |
| [cargo_metadata 0.23.1](https://github.com/oli-obk/cargo_metadata) | MIT |
| [cargo-platform 0.3.5](https://github.com/rust-lang/cargo) | MIT OR Apache-2.0 |
| [cfb 0.14.0](https://github.com/mdsteele/rust-cfb) | MIT |
| [cfg-if 1.0.5](https://github.com/rust-lang/cfg-if) | MIT OR Apache-2.0 |
| [chacha20 0.10.2](https://github.com/RustCrypto/stream-ciphers) | MIT OR Apache-2.0 |
| [clap 4.6.10](https://github.com/clap-rs/clap) | MIT OR Apache-2.0 |
| [clap_builder 4.6.10](https://github.com/clap-rs/clap) | MIT OR Apache-2.0 |
| [clap_derive 4.6.9](https://github.com/clap-rs/clap) | MIT OR Apache-2.0 |
| [clap_lex 1.1.2](https://github.com/clap-rs/clap) | MIT OR Apache-2.0 |
| [clipboard-win 5.5.1](https://github.com/DoumanAsh/clipboard-win) | BSL-1.0 |
| [cobs 0.3.0](https://github.com/jamesmunns/cobs.rs) | MIT OR Apache-2.0 |
| [colorchoice 1.0.6](https://github.com/rust-cli/anstyle.git) | MIT OR Apache-2.0 |
| [concurrent-queue 2.5.0](https://github.com/smol-rs/concurrent-queue) | Apache-2.0 OR MIT |
| [const-oid 0.10.3](https://github.com/RustCrypto/formats) | Apache-2.0 OR MIT |
| [cookie 0.18.4](https://github.com/SergioBenitez/cookie-rs) | MIT OR Apache-2.0 |
| [core-foundation 0.10.1](https://github.com/servo/core-foundation-rs) | MIT OR Apache-2.0 |
| [core-foundation-sys 0.8.7](https://github.com/servo/core-foundation-rs) | MIT OR Apache-2.0 |
| [core-graphics 0.25.0](https://github.com/servo/core-foundation-rs) | MIT OR Apache-2.0 |
| [core-graphics-types 0.2.0](https://github.com/servo/core-foundation-rs) | MIT OR Apache-2.0 |
| [cpufeatures 0.3.2](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 |
| [crc32fast 1.5.6](https://github.com/srijs/rust-crc32fast) | MIT OR Apache-2.0 |
| [crossbeam-channel 0.5.17](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 |
| [crossbeam-deque 0.8.8](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 |
| [crossbeam-epoch 0.9.21](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 |
| [crossbeam-utils 0.8.23](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 |
| [crypto-common 0.2.2](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 |
| [cssparser 0.38.0](https://github.com/servo/rust-cssparser) | MPL-2.0 |
| [cssparser-macros 0.7.1](https://github.com/servo/rust-cssparser) | MPL-2.0 |
| [ctor 1.0.15](https://github.com/mmastrac/linktime) | Apache-2.0 OR MIT |
| [darling 0.24.1](https://github.com/TedDriggs/darling) | MIT |
| [darling_core 0.24.1](https://github.com/TedDriggs/darling) | MIT |
| [darling_macro 0.24.1](https://github.com/TedDriggs/darling) | MIT |
| [dbus 0.9.12](https://github.com/diwic/dbus-rs) | Apache-2.0/MIT |
| [deranged 0.5.9](https://github.com/jhpratt/deranged) | MIT OR Apache-2.0 |
| [derive_more 2.1.1](https://github.com/JelteF/derive_more) | MIT |
| [derive_more-impl 2.1.1](https://github.com/JelteF/derive_more) | MIT |
| [digest 0.11.3](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 |
| [dirs 6.0.0](https://github.com/soc/dirs-rs) | MIT OR Apache-2.0 |
| [dirs 7.0.0](https://codeberg.org/dirs/dirs-rs) | MIT OR Apache-2.0 |
| [dirs-sys 0.5.0](https://github.com/dirs-dev/dirs-sys-rs) | MIT OR Apache-2.0 |
| [dispatch2 0.3.1](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [displaydoc 0.2.7](https://github.com/yaahc/displaydoc) | MIT OR Apache-2.0 |
| [dlopen2 0.8.2](https://github.com/OpenByteDev/dlopen2) | MIT |
| [dlopen2_derive 0.4.3](https://github.com/OpenByteDev/dlopen2) | MIT |
| [dom_query 0.30.1](https://github.com/niklak/dom_query) | MIT |
| [downcast-rs 1.2.1](https://github.com/marcianx/downcast-rs) | MIT/Apache-2.0 |
| [dpi 0.1.2](https://github.com/rust-windowing/winit) | Apache-2.0 AND MIT |
| [dtoa 1.0.11](https://github.com/dtolnay/dtoa) | MIT OR Apache-2.0 |
| [dtoa-short 0.3.5](https://github.com/upsuper/dtoa-short) | MPL-2.0 |
| [dunce 1.0.5](https://gitlab.com/kornelski/dunce) | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| [dyn-clone 1.0.20](https://github.com/dtolnay/dyn-clone) | MIT OR Apache-2.0 |
| [either 1.19.0](https://github.com/rayon-rs/either) | MIT OR Apache-2.0 |
| [embed_plist 1.2.2](https://github.com/nvzqz/embed-plist-rs) | MIT OR Apache-2.0 |
| [endi 1.1.1](https://github.com/zeenix/endi) | MIT |
| [enumflags2 0.7.12](https://github.com/meithecatte/enumflags2) | MIT OR Apache-2.0 |
| [enumflags2_derive 0.7.12](https://github.com/meithecatte/enumflags2) | MIT OR Apache-2.0 |
| [equivalent 1.0.3](https://github.com/indexmap-rs/equivalent) | Apache-2.0 OR MIT |
| [erased-serde 0.4.12](https://github.com/dtolnay/erased-serde) | MIT OR Apache-2.0 |
| [errno 0.3.15](https://github.com/lambda-fairy/rust-errno) | MIT OR Apache-2.0 |
| [error-code 3.4.1](https://github.com/DoumanAsh/error-code) | BSL-1.0 |
| [event-listener 5.4.2](https://github.com/smol-rs/event-listener) | Apache-2.0 OR MIT |
| [event-listener-strategy 0.5.4](https://github.com/smol-rs/event-listener-strategy) | Apache-2.0 OR MIT |
| [fastrand 2.5.0](https://github.com/smol-rs/fastrand) | Apache-2.0 OR MIT |
| [fax 0.2.7](https://github.com/pdf-rs/fax) | MIT |
| [fdeflate 0.3.7](https://github.com/image-rs/fdeflate) | MIT OR Apache-2.0 |
| [field-offset 0.3.7](https://github.com/Diggsey/rust-field-offset) | MIT OR Apache-2.0 |
| [fixedbitset 0.5.9](https://github.com/petgraph/fixedbitset) | MIT OR Apache-2.0 |
| [flate2 1.1.11](https://github.com/rust-lang/flate2-rs) | MIT OR Apache-2.0 |
| [fnv 1.0.7](https://github.com/servo/rust-fnv) | Apache-2.0 / MIT |
| [foldhash 0.1.5](https://github.com/orlp/foldhash) | Zlib |
| [foldhash 0.2.0](https://github.com/orlp/foldhash) | Zlib |
| [foreign-types 0.5.0](https://github.com/sfackler/foreign-types) | MIT/Apache-2.0 |
| [foreign-types-macros 0.2.4](https://github.com/sfackler/foreign-types) | MIT/Apache-2.0 |
| [foreign-types-shared 0.3.1](https://github.com/sfackler/foreign-types) | MIT/Apache-2.0 |
| [form_urlencoded 1.2.3](https://github.com/servo/rust-url) | MIT OR Apache-2.0 |
| [futures-channel 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-core 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-executor 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-io 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-lite 2.7.0](https://github.com/smol-rs/futures-lite) | Apache-2.0 OR MIT |
| [futures-macro 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-task 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [futures-util 0.3.34](https://github.com/rust-lang/futures-rs) | MIT OR Apache-2.0 |
| [gdk 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gdk-pixbuf 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [gdk-pixbuf-sys 0.22.9](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [gdk-sys 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gdkwayland-sys 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gdkx11 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gdkx11-sys 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gethostname 1.1.0](https://codeberg.org/swsnr/gethostname.rs.git) | Apache-2.0 |
| [getrandom 0.3.4](https://github.com/rust-random/getrandom) | MIT OR Apache-2.0 |
| [getrandom 0.4.4](https://github.com/rust-random/getrandom) | MIT OR Apache-2.0 |
| [gio 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [gio-sys 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [glib 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [glib-macros 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [glib-sys 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [glob 0.3.4](https://github.com/rust-lang/glob) | MIT OR Apache-2.0 |
| [global-hotkey 0.8.0](https://github.com/tauri-apps/global-hotkey) | Apache-2.0 OR MIT |
| [gobject-sys 0.22.9](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [gtk 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gtk-sys 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [gtk3-macros 0.19.0](https://github.com/gtk-rs/gtk3-rs) | MIT |
| [half 2.7.1](https://github.com/VoidStarKat/half-rs) | MIT OR Apache-2.0 |
| [hash32 0.2.1](https://github.com/japaric/hash32) | MIT OR Apache-2.0 |
| [hashbrown 0.12.3](https://github.com/rust-lang/hashbrown) | MIT OR Apache-2.0 |
| [hashbrown 0.15.5](https://github.com/rust-lang/hashbrown) | MIT OR Apache-2.0 |
| [hashbrown 0.17.2](https://github.com/rust-lang/hashbrown) | MIT OR Apache-2.0 |
| [heapless 0.7.17](https://github.com/japaric/heapless) | MIT OR Apache-2.0 |
| [heck 0.5.0](https://github.com/withoutboats/heck) | MIT OR Apache-2.0 |
| [hex 0.4.3](https://github.com/KokaKiwi/rust-hex) | MIT OR Apache-2.0 |
| [html5ever 0.40.1](https://github.com/servo/html5ever) | MIT OR Apache-2.0 |
| [http 1.6.0](https://github.com/hyperium/http) | MIT OR Apache-2.0 |
| [hybrid-array 0.4.16](https://github.com/RustCrypto/hybrid-array) | MIT OR Apache-2.0 |
| [ico 0.6.0](https://github.com/mdsteele/rust-ico) | MIT |
| [icu_collections 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_locale_core 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_normalizer 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_normalizer_data 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_properties 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_properties_data 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [icu_provider 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [ident_case 1.0.1](https://github.com/TedDriggs/ident_case) | MIT/Apache-2.0 |
| [idna 1.1.0](https://github.com/servo/rust-url/) | MIT OR Apache-2.0 |
| [idna_adapter 1.2.2](https://github.com/hsivonen/idna_adapter) | Apache-2.0 OR MIT |
| [image 0.25.10](https://github.com/image-rs/image) | MIT OR Apache-2.0 |
| [indexmap 1.9.3](https://github.com/bluss/indexmap) | Apache-2.0 OR MIT |
| [indexmap 2.15.0](https://github.com/indexmap-rs/indexmap) | Apache-2.0 OR MIT |
| [infer 0.22.0](https://github.com/bojand/infer) | MIT |
| [inotify 0.11.5](https://github.com/hannobraun/inotify-rs) | ISC |
| [inotify-sys 0.1.8](https://github.com/hannobraun/inotify-sys) | ISC |
| [is_terminal_polyfill 1.70.2](https://github.com/polyfill-rs/is_terminal_polyfill) | MIT OR Apache-2.0 |
| [itoa 1.0.19](https://github.com/dtolnay/itoa) | MIT OR Apache-2.0 |
| [javascriptcore-rs 2.1.0](https://github.com/tauri-apps/javascriptcore-rs) | MIT |
| [javascriptcore-rs-sys 2.1.0](https://github.com/tauri-apps/javascriptcore-rs) | MIT |
| [json-patch 5.0.0](https://github.com/idubrov/json-patch) | MIT/Apache-2.0 |
| [jsonptr 0.8.2](https://github.com/chanced/jsonptr) | MIT OR Apache-2.0 |
| [keyboard-types 0.7.0](https://github.com/pyfisch/keyboard-types) | MIT OR Apache-2.0 |
| [keyboard-types 0.8.3](https://github.com/rust-windowing/keyboard-types) | MIT OR Apache-2.0 |
| libappindicator 0.10.0 | Apache-2.0 OR MIT |
| libappindicator-sys 0.10.0 | Apache-2.0 OR MIT |
| [libc 0.2.192](https://github.com/rust-lang/libc) | MIT OR Apache-2.0 |
| [libdbus-sys 0.2.7](https://github.com/diwic/dbus-rs) | Apache-2.0/MIT |
| [libloading 0.9.1](https://github.com/nagisa/rust_libloading/) | ISC |
| [linked-hash-map 0.5.6](https://github.com/contain-rs/linked-hash-map) | MIT/Apache-2.0 |
| [linux-raw-sys 0.12.1](https://github.com/sunfishcode/linux-raw-sys) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [litemap 0.8.3](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [lock_api 0.4.14](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 |
| [log 0.4.35](https://github.com/rust-lang/log) | MIT OR Apache-2.0 |
| [lru-cache 0.1.2](https://github.com/contain-rs/lru-cache) | MIT/Apache-2.0 |
| [mac-notification-sys 0.6.16](https://github.com/h4llow3En/mac-notification-sys) | MIT/Apache-2.0 |
| [markup5ever 0.40.0](https://github.com/servo/html5ever) | MIT OR Apache-2.0 |
| [memchr 2.8.4](https://github.com/BurntSushi/memchr) | Unlicense OR MIT |
| [memoffset 0.9.1](https://github.com/Gilnaa/memoffset) | MIT |
| [mime 0.3.18](https://github.com/hyperium/mime) | MIT OR Apache-2.0 |
| [minimal-lexical 0.2.1](https://github.com/Alexhuszagh/minimal-lexical) | MIT/Apache-2.0 |
| [miniz_oxide 0.8.9](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT OR Zlib OR Apache-2.0 |
| [miniz_oxide 0.9.1](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT OR Zlib OR Apache-2.0 |
| [mio 1.2.6](https://github.com/tokio-rs/mio) | MIT |
| [moxcms 0.8.2](https://github.com/awxkee/moxcms.git) | BSD-3-Clause OR Apache-2.0 |
| [muda 0.22.3](https://github.com/tauri-apps/muda) | Apache-2.0 OR MIT |
| [new_debug_unreachable 1.0.6](https://github.com/mbrubeck/rust-debug-unreachable) | MIT |
| [nix 0.31.4](https://github.com/nix-rust/nix) | MIT |
| [nom 7.1.3](https://github.com/Geal/nom) | MIT |
| [nom 8.0.0](https://github.com/rust-bakery/nom) | MIT |
| [notify 9.0.1](https://github.com/notify-rs/notify.git) | CC0-1.0 |
| [notify-rust 4.19.1](https://github.com/hoodie/notify-rust) | MIT OR Apache-2.0 |
| [notify-types 2.3.1](https://github.com/notify-rs/notify.git) | MIT OR Apache-2.0 |
| [num_cpus 1.17.0](https://github.com/seanmonstar/num_cpus) | MIT OR Apache-2.0 |
| [num-conv 0.2.2](https://github.com/jhpratt/num-conv) | MIT OR Apache-2.0 |
| [num-traits 0.2.19](https://github.com/rust-num/num-traits) | MIT OR Apache-2.0 |
| [objc2 0.6.5](https://github.com/madsmtm/objc2) | MIT |
| [objc2-app-kit 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-foundation 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-graphics 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-services 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-encode 4.1.0](https://github.com/madsmtm/objc2) | MIT |
| [objc2-exception-helper 0.1.1](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-foundation 0.3.2](https://github.com/madsmtm/objc2) | MIT |
| [objc2-quartz-core 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-security 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-service-management 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-uniform-type-identifiers 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [objc2-web-kit 0.3.2](https://github.com/madsmtm/objc2) | Zlib OR Apache-2.0 OR MIT |
| [ocrs 0.14.0](https://github.com/robertknight/ocrs) | MIT OR Apache-2.0 |
| [once_cell 1.21.4](https://github.com/matklad/once_cell) | MIT OR Apache-2.0 |
| [once_cell_polyfill 1.70.2](https://github.com/polyfill-rs/once_cell_polyfill) | MIT OR Apache-2.0 |
| [oncemutex 0.1.1](https://github.com/reem/rust-once-mutex.git) | MIT/Apache-2.0 |
| [option-ext 0.2.0](https://github.com/soc/option-ext.git) | MPL-2.0 |
| [ordered-stream 0.2.1](https://github.com/z-galaxy/ordered-stream) | MIT OR Apache-2.0 |
| [os_info 3.15.0](https://github.com/stanislav-tkach/os_info) | MIT |
| [os_pipe 1.2.4](https://github.com/oconnor663/os_pipe.rs) | MIT |
| [pango 0.22.9](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [pango-sys 0.22.11](https://github.com/gtk-rs/gtk-rs-core) | MIT |
| [parking 2.2.1](https://github.com/smol-rs/parking) | Apache-2.0 OR MIT |
| [parking_lot 0.12.5](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 |
| [parking_lot_core 0.9.12](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 |
| [percent-encoding 2.3.2](https://github.com/servo/rust-url/) | MIT OR Apache-2.0 |
| [petgraph 0.8.3](https://github.com/petgraph/petgraph) | MIT OR Apache-2.0 |
| [phf 0.14.0](https://github.com/rust-phf/rust-phf) | MIT |
| [phf_generator 0.14.0](https://github.com/rust-phf/rust-phf) | MIT |
| [phf_macros 0.14.0](https://github.com/rust-phf/rust-phf) | MIT |
| [phf_shared 0.14.0](https://github.com/rust-phf/rust-phf) | MIT |
| [phonenumber 0.3.10+9.0.33](https://github.com/whisperfish/rust-phonenumber) | Apache-2.0 |
| [pin-project-lite 0.2.19](https://github.com/taiki-e/pin-project-lite) | Apache-2.0 OR MIT |
| [piper 0.2.5](https://github.com/smol-rs/piper) | MIT OR Apache-2.0 |
| [plist 1.11.0](https://github.com/ebarnard/rust-plist/) | MIT |
| [png 0.18.1](https://github.com/image-rs/image-png) | MIT OR Apache-2.0 |
| [polling 3.12.0](https://github.com/smol-rs/polling) | Apache-2.0 OR MIT |
| [postcard 1.2.0](https://github.com/jamesmunns/postcard) | MIT OR Apache-2.0 |
| [potential_utf 0.1.6](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [powerfmt 0.2.1](https://github.com/jhpratt/powerfmt) | MIT OR Apache-2.0 |
| [precomputed-hash 0.1.1](https://github.com/emilio/precomputed-hash) | MIT |
| [proc-macro-crate 3.5.0](https://github.com/bkchr/proc-macro-crate) | MIT OR Apache-2.0 |
| [proc-macro2 1.0.112](https://github.com/dtolnay/proc-macro2) | MIT OR Apache-2.0 |
| [pxfm 0.2.4](https://github.com/awxkee/pxfm) | BSD-3-Clause OR Apache-2.0 |
| [quick-error 2.0.1](http://github.com/tailhook/quick-error) | MIT/Apache-2.0 |
| [quick-xml 0.41.0](https://github.com/tafia/quick-xml) | MIT |
| [quick-xml 0.42.0](https://github.com/tafia/quick-xml) | MIT |
| [quote 1.0.47](https://github.com/dtolnay/quote) | MIT OR Apache-2.0 |
| [rand 0.10.5](https://github.com/rust-random/rand) | MIT OR Apache-2.0 |
| [rand_core 0.10.1](https://github.com/rust-random/rand_core) | MIT OR Apache-2.0 |
| [raw-window-handle 0.6.2](https://github.com/rust-windowing/raw-window-handle) | MIT OR Apache-2.0 OR Zlib |
| [rayon 1.12.0](https://github.com/rayon-rs/rayon) | MIT OR Apache-2.0 |
| [rayon-core 1.13.0](https://github.com/rayon-rs/rayon) | MIT OR Apache-2.0 |
| [regex 1.13.2](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 |
| [regex-automata 0.4.19](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 |
| [regex-cache 0.2.1](https://github.com/1aim/rust-regex-cache) | MIT |
| [regex-syntax 0.6.29](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 |
| [regex-syntax 0.8.12](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 |
| [rfd 0.18.0](https://github.com/PolyMeilex/rfd) | MIT |
| [rten 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-base 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-gemm 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-imageproc 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-onnx 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-parallel 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-sequence 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-shape-inference 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-simd 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-tensor 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rten-vecmath 0.28.0](https://github.com/robertknight/rten) | MIT OR Apache-2.0 |
| [rustc-hash 2.1.5](https://github.com/rust-lang/rustc-hash) | Apache-2.0 OR MIT |
| [rustix 1.1.7](https://github.com/bytecodealliance/rustix) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [same-file 1.0.6](https://github.com/BurntSushi/same-file) | Unlicense/MIT |
| [schemars 0.8.22](https://github.com/GREsau/schemars) | MIT |
| [schemars_derive 0.8.22](https://github.com/GREsau/schemars) | MIT |
| [scopeguard 1.2.0](https://github.com/bluss/scopeguard) | MIT OR Apache-2.0 |
| [selectors 0.41.0](https://github.com/servo/stylo) | MPL-2.0 |
| [semver 1.0.28](https://github.com/dtolnay/semver) | MIT OR Apache-2.0 |
| [serde 1.0.230](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 |
| [serde_core 1.0.230](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 |
| [serde_derive 1.0.230](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 |
| [serde_derive_internals 0.29.1](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 |
| [serde_json 1.0.157](https://github.com/serde-rs/json) | MIT OR Apache-2.0 |
| [serde_repr 0.1.21](https://github.com/dtolnay/serde-repr) | MIT OR Apache-2.0 |
| [serde_spanned 1.1.3](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [serde_with 3.25.0](https://github.com/jonasbb/serde_with/) | MIT OR Apache-2.0 |
| [serde_with_macros 3.25.0](https://github.com/jonasbb/serde_with/) | MIT OR Apache-2.0 |
| [serde-untagged 0.1.9](https://github.com/dtolnay/serde-untagged) | MIT OR Apache-2.0 |
| [serialize-to-javascript 0.1.2](https://github.com/chippers/serialize-to-javascript) | MIT OR Apache-2.0 |
| [serialize-to-javascript-impl 0.1.2](https://github.com/chippers/serialize-to-javascript) | MIT OR Apache-2.0 |
| [servo_arc 0.5.0](https://github.com/servo/stylo) | MIT OR Apache-2.0 |
| [sha2 0.11.3](https://github.com/RustCrypto/hashes) | MIT OR Apache-2.0 |
| [signal-hook-registry 1.4.9](https://github.com/vorner/signal-hook) | MIT OR Apache-2.0 |
| [simd-adler32 0.3.10](https://github.com/mcountryman/simd-adler32) | MIT |
| [siphasher 1.0.6](https://github.com/jedisct1/rust-siphash) | MIT OR Apache-2.0 |
| [slab 0.4.12](https://github.com/tokio-rs/slab) | MIT |
| [smallvec 1.16.7](https://github.com/smallvec/smallvec) | MIT OR Apache-2.0 |
| [smappservice-rs 0.1.3](https://github.com/gethopp/smappservice-rs) | MIT |
| [socket2 0.6.7](https://github.com/rust-lang/socket2) | MIT OR Apache-2.0 |
| [soup3 0.9.0](https://gitlab.gnome.org/World/Rust/soup3-rs) | MIT |
| [soup3-sys 0.9.0](https://gitlab.gnome.org/World/Rust/soup3-rs) | MIT |
| [spin 0.9.9](https://github.com/mvdnes/spin-rs.git) | MIT |
| [stable_deref_trait 1.2.1](https://github.com/storyyeller/stable_deref_trait) | MIT OR Apache-2.0 |
| [string_cache 0.11.0](https://github.com/servo/string-cache) | MIT OR Apache-2.0 |
| [strsim 0.11.1](https://github.com/rapidfuzz/strsim-rs) | MIT |
| [strum 0.27.2](https://github.com/Peternator7/strum) | MIT |
| [strum_macros 0.27.2](https://github.com/Peternator7/strum) | MIT |
| [swift-rs 1.0.9](https://github.com/Brendonovich/swift-rs) | MIT OR Apache-2.0 |
| [syn 2.0.119](https://github.com/dtolnay/syn) | MIT OR Apache-2.0 |
| [syn 3.0.10](https://github.com/dtolnay/syn) | MIT OR Apache-2.0 |
| [synstructure 0.14.0](https://github.com/mystor/synstructure) | MIT |
| [tao 0.38.0](https://github.com/tauri-apps/tao) | Apache-2.0 |
| [tauri 2.13.1](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-codegen 2.8.1](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-macros 2.8.1](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-plugin-autostart 2.7.0](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-plugin-dialog 2.9.0](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-plugin-fs 2.8.0](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-plugin-global-shortcut 2.4.1](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-plugin-notification 2.8.1](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-plugin-single-instance 2.5.5](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT |
| [tauri-runtime 2.13.1](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-runtime-wry 2.14.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-utils 2.11.1](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |
| [tauri-winrt-notification 0.8.1](https://github.com/tauri-apps/winrt-notification) | MIT OR Apache-2.0 |
| [tempfile 3.27.0](https://github.com/Stebalien/tempfile) | MIT OR Apache-2.0 |
| [tendril 0.5.1](https://github.com/servo/html5ever) | MIT OR Apache-2.0 |
| [thiserror 2.0.24](https://github.com/dtolnay/thiserror) | MIT OR Apache-2.0 |
| [thiserror-impl 2.0.24](https://github.com/dtolnay/thiserror) | MIT OR Apache-2.0 |
| [tiff 0.11.3](https://github.com/image-rs/image-tiff) | MIT |
| [time 0.3.55](https://github.com/time-rs/time) | MIT OR Apache-2.0 |
| [time-core 0.1.9](https://github.com/time-rs/time) | MIT OR Apache-2.0 |
| [time-macros 0.2.32](https://github.com/time-rs/time) | MIT OR Apache-2.0 |
| [tinystr 0.8.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [tokio 1.55.0](https://github.com/tokio-rs/tokio) | MIT |
| [toml 1.2.3+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [toml_datetime 1.1.3+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [toml_edit 0.25.22+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [toml_parser 1.1.7+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [toml_writer 1.2.0+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 |
| [tracing 0.1.45](https://github.com/tokio-rs/tracing) | MIT |
| [tracing-attributes 0.1.32](https://github.com/tokio-rs/tracing) | MIT |
| [tracing-core 0.1.37](https://github.com/tokio-rs/tracing) | MIT |
| [tray-icon 0.27.0](https://github.com/tauri-apps/tray-icon) | MIT OR Apache-2.0 |
| [tree_magic_mini 3.2.2](https://github.com/mbrubeck/tree_magic/) | MIT |
| [typeid 1.0.3](https://github.com/dtolnay/typeid) | MIT OR Apache-2.0 |
| [typenum 1.20.1](https://github.com/paholg/typenum) | MIT OR Apache-2.0 |
| [unicode-ident 1.0.27](https://github.com/dtolnay/unicode-ident) | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-segmentation 1.14.0](https://github.com/unicode-rs/unicode-segmentation) | MIT OR Apache-2.0 |
| [url 2.5.9](https://github.com/servo/rust-url) | MIT OR Apache-2.0 |
| [urlpattern 0.6.0](https://github.com/denoland/rust-urlpattern) | MIT |
| [utf_types 1.0.0](https://github.com/hsivonen/utf_types) | Apache-2.0 OR MIT |
| [utf8_iter 1.1.0](https://github.com/hsivonen/utf8_iter) | Apache-2.0 OR MIT |
| [utf8parse 0.2.2](https://github.com/alacritty/vte) | Apache-2.0 OR MIT |
| [uuid 1.30.0](https://github.com/uuid-rs/uuid) | Apache-2.0 OR MIT |
| [walkdir 2.5.1](https://github.com/BurntSushi/walkdir) | Unlicense/MIT |
| [wayland-backend 0.3.17](https://github.com/smithay/wayland-rs) | MIT |
| [wayland-client 0.31.15](https://github.com/smithay/wayland-rs) | MIT |
| [wayland-protocols 0.32.13](https://github.com/smithay/wayland-rs) | MIT |
| [wayland-protocols-wlr 0.3.12](https://github.com/smithay/wayland-rs) | MIT |
| [wayland-scanner 0.31.11](https://github.com/smithay/wayland-rs) | MIT |
| [wayland-sys 0.31.11](https://github.com/smithay/wayland-rs) | MIT |
| [web_atoms 0.3.0](https://github.com/servo/html5ever) | MIT OR Apache-2.0 |
| [web-time 1.1.0](https://github.com/daxpedda/web-time) | MIT OR Apache-2.0 |
| [webkit2gtk 3.1.0](https://github.com/tauri-apps/webkit2gtk-rs) | MIT |
| [webkit2gtk-sys 3.1.0](https://github.com/tauri-apps/webkit2gtk-rs) | MIT |
| [webview2-com 0.39.1](https://github.com/wravery/webview2-rs) | MIT |
| [webview2-com-macros 0.8.1](https://github.com/wravery/webview2-rs) | MIT |
| [webview2-com-sys 0.39.1](https://github.com/wravery/webview2-rs) | MIT |
| [weezl 0.1.12](https://github.com/image-rs/weezl) | MIT OR Apache-2.0 |
| [winapi-util 0.1.11](https://github.com/BurntSushi/winapi-util) | Unlicense OR MIT |
| [window-vibrancy 0.8.1](https://github.com/tauri-apps/tauri-plugin-vibrancy) | Apache-2.0 OR MIT |
| [windows 0.62.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows_x86_64_msvc 0.52.6](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-collections 0.3.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-core 0.62.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-future 0.3.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-implement 0.60.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-interface 0.59.3](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-link 0.101.0](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-link 0.2.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-numerics 0.3.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-registry 0.6.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-result 0.4.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-strings 0.5.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-sys 0.101.0](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-sys 0.59.0](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-sys 0.61.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-targets 0.52.6](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-threading 0.2.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [windows-version 0.1.7](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 |
| [winnow 1.0.5](https://github.com/winnow-rs/winnow) | MIT |
| [wl-clipboard-rs 0.9.5](https://github.com/YaLTeR/wl-clipboard-rs) | MIT OR Apache-2.0 |
| [writeable 0.6.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [wry 0.58.2](https://github.com/tauri-apps/wry) | Apache-2.0 OR MIT |
| [x11 2.21.0](https://github.com/AltF02/x11-rs.git) | MIT |
| [x11-dl 2.21.0](https://github.com/AltF02/x11-rs.git) | MIT |
| [x11rb 0.13.2](https://github.com/psychon/x11rb) | MIT OR Apache-2.0 |
| [x11rb-protocol 0.13.2](https://github.com/psychon/x11rb) | MIT OR Apache-2.0 |
| [xkeysym 0.2.1](https://github.com/notgull/xkeysym) | MIT OR Apache-2.0 OR Zlib |
| [xxhash-rust 0.8.21](https://github.com/DoumanAsh/xxhash-rust) | BSL-1.0 |
| [yoke 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [yoke-derive 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zbus 5.19.0](https://github.com/z-galaxy/zbus/) | MIT |
| [zbus 6.9.0](https://github.com/z-galaxy/zbus/) | MIT |
| [zbus_macros 5.19.0](https://github.com/z-galaxy/zbus/) | MIT |
| [zbus_macros 6.9.0](https://github.com/z-galaxy/zbus/) | MIT |
| [zbus_names 4.3.5](https://github.com/z-galaxy/zbus/) | MIT |
| [zbus_utils 6.2.0](https://github.com/z-galaxy/zbus/) | MIT |
| [zcheapstr 1.4.0](https://github.com/z-galaxy/zcheapstr/) | MIT |
| [zerocopy 0.8.66](https://github.com/google/zerocopy) | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive 0.8.66](https://github.com/google/zerocopy) | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerofrom 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zerofrom-derive 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zerotrie 0.2.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zerovec 0.11.9](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zerovec-derive 0.11.7](https://github.com/unicode-org/icu4x) | Unicode-3.0 |
| [zmij 1.0.23](https://github.com/dtolnay/zmij) | MIT |
| [zocket 0.2.2](https://github.com/z-galaxy/zocket) | MIT |
| [zruntime 0.2.5](https://github.com/z-galaxy/zruntime) | MIT |
| [zune-core 0.5.6](https://github.com/etemesi254/zune-image) | MIT OR Apache-2.0 OR Zlib |
| [zune-jpeg 0.5.19](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | MIT OR Apache-2.0 OR Zlib |
| [zvariant 5.15.1](https://github.com/z-galaxy/zbus/) | MIT |
| [zvariant_derive 5.15.1](https://github.com/z-galaxy/zbus/) | MIT |
| [zvariant_utils 4.2.0](https://github.com/z-galaxy/zbus/) | MIT |

<!-- Generated by scripts/third-party.mjs -->

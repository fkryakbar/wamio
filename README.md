# Wamio

Wamio is an unofficial WhatsApp desktop client for Linux, macOS and Windows. It is an independent fork of [ZapFast](https://github.com/crmne/zapfast), built with Rust, egui, fastframe and whatsapp-rust.

## Build and run

Use the Rust toolchain pinned in `rust-toolchain.toml` and the platform build dependencies listed in [ZapFast's build guide](https://zapfast.rocks/getting-started/). The ZapFast download page, install script and package recipes are for **ZapFast**, not Wamio.

```sh
git clone --branch custom https://github.com/fkryakbar/wamio.git
cd wamio
cargo build --locked --release --bin wamio
```

Run `target/release/wamio` on Linux or macOS, or `target\release\wamio.exe` on Windows. The source-built executable is the supported starting point; there is no Wamio installer release yet. To inspect the interface without linking an account, run `cargo run --locked --features demo -- --demo`.

To make a macOS app bundle locally, run `bash packaging/macos/bundle.sh target/release/wamio target/Wamio.app <version>` with the version in `Cargo.toml`. The Wamio bundle uses `io.github.fkryakbar.wamio`. On Linux, an optional launcher is available in `packaging/applications/wamio.desktop`; install the binary on your `PATH` and the icon as `wamio.svg` if installing the launcher manually.

## Local data

Wamio does not migrate or reuse data from ZapFast, FastsApp or FastWhatsApp. Link it as a new device in WhatsApp. Default locations (XDG environment overrides still apply on Linux):

- **Windows:** settings in `%APPDATA%\fkryakbar\wamio\config`; account data and logs in `%LOCALAPPDATA%\fkryakbar\wamio\data`; caches in `%LOCALAPPDATA%\fkryakbar\wamio\cache`.
- **macOS:** settings and account data in `~/Library/Application Support/io.github.fkryakbar.wamio`; caches in `~/Library/Caches/io.github.fkryakbar.wamio`.
- **Linux:** settings in `~/.config/wamio`, account data and logs in `~/.local/state/wamio`, caches in `~/.cache/wamio`.

## Upstream updates

The **Sync ZapFast main** workflow lives on `custom`, the default branch. It checks `crmne/zapfast:main` at minute 23 of each hour and fast-forwards only `fkryakbar/wamio:main`. To check immediately, run it manually from the Actions tab with `custom` selected. It never force-pushes, merges into `custom`, or creates a release.

If `main` has diverged, the workflow fails without overwriting it. If GitHub rejects the built-in token when a sync adds or changes upstream workflow files, an authorized maintainer can apply that fast-forward manually. Keep Wamio-specific commits on `custom`.

To update Wamio itself, merge the synced `main` into `custom`, run the checks and rebuild. The in-app ZapFast updater remains disabled so it cannot replace a Wamio build.

## Credits and license

Wamio retains the [MIT license](LICENSE), [third-party notices](THIRD-PARTY-NOTICES.md), and attribution to ZapFast and its contributors. It is not affiliated with WhatsApp or Meta. See [ZapFast's account safety notes](https://zapfast.rocks/what-is-zapfast/#account-safety) for background on unofficial clients.

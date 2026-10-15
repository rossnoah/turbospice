# Releasing the desktop app

`pnpm release` (in `app/`, script `app/scripts/release.mjs`) builds every installer on this Mac, publishes them to **https://download.turbospice.net** (the R2 bucket `turbospice-downloads`), and updates the manifest that installed copies check for updates. The browser build is deployed separately, with `pnpm deploy:web`.

## Cutting a release

```sh
cd app
pnpm release bump 0.2.0          # package.json, tauri.conf.json, Cargo.toml (+ Cargo.lock)
git commit -am "release: 0.2.0"
pnpm release --notes "Faster transient analysis; KiCad 9 import."
git push origin v0.2.0           # the script tags the release locally
```

The script stops if the tree is dirty, or if the version isn't newer than the published one. Then it runs the typecheck, lint and tests, and builds:

| Platform | Built by | Output |
|---|---|---|
| macOS | `tauri build --target universal-apple-darwin`, signed with the Developer ID certificate. Tauri notarizes the app; the script notarizes and staples the .dmg | `TurboSpice_<v>_universal.dmg`, updater `….app.tar.gz` |
| Windows x64 | cross-compiled with `cargo-xwin` + NSIS | `TurboSpice_<v>_x64-setup.exe` (also the updater payload) |
| Linux x86_64 | `podman`, Ubuntu 22.04 amd64 under Rosetta (`app/scripts/release/linux.Containerfile`) | `TurboSpice_<v>_amd64.AppImage` (updater payload), `.deb` |

Files are staged in `app/release/<version>/` and then uploaded. `latest.json` goes up last; once it's up, installed copies start updating.

Options: `--platforms mac,windows,linux`, `--notes-file path`, `--dry-run` (build and stage only), `--skip-checks`, `--allow-dirty`.

## Download URLs

- Fixed links for the website: `https://download.turbospice.net/latest/TurboSpice-mac.dmg`, `…/latest/TurboSpice-windows-x64-setup.exe`, `…/latest/TurboSpice-linux-x86_64.AppImage`, `…/latest/TurboSpice-linux-amd64.deb`. The browser build offers them in its title bar's Download app picker, and in Help › Download the Desktop App.
- Every release's files: `…/releases/<version>/`, with `SHA256SUMS.txt`.
- Updater manifest: `…/latest.json`.
- The browser build's title bar has a **Download app** picker (`app/src/app/DownloadApp.tsx`) that reads the version from `latest.json`. The bucket's CORS rule allows `https://turbospice.net` and `http://localhost:1420` (`wrangler r2 bucket cors list turbospice-downloads`).

## Auto-update

The app uses `tauri-plugin-updater` (`app/src/app/updater.ts`). A few seconds after launch it checks `latest.json` (Settings › About can turn this off). Help › Check for Updates… (on macOS, TurboSpice › Check for Updates…) checks on request. Before installing, it closes the documents, asking to save unsaved changes, and then restarts the app.

Updates are signed with the key `~/.tauri/turbospice-updater.key`. Its password is in the login keychain item `turbospice-updater-key`, and the public key is in `tauri.conf.json` (`plugins.updater.pubkey`). **Back up the key and its password.** Without them, installed copies can never update again; users would have to reinstall by hand.

## One-time setup on a new Mac

```sh
brew install nsis llvm lld podman
cargo install --locked cargo-xwin
rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc
podman machine init --memory 8192
printf '[machine]\nrosetta = true\n' >> ~/.config/containers/containers.conf
# Notarization: make an app-specific password at account.apple.com
# (Sign-In and Security › App-Specific Passwords), then store and check it:
pnpm release setup-notary <your Apple ID>
# Updater key: restore ~/.tauri/turbospice-updater.key and its keychain item from the backup
pnpm exec wrangler login
```

The release script checks all of this before it builds and lists anything missing.

## Known gaps

- **The Windows installer is unsigned**, so SmartScreen warns on first run ("Windows protected your PC" › More info › Run anyway). Fixing this needs a code-signing certificate or Azure Trusted Signing; Tauri can sign through a `signCommand`.
- No Windows ARM64 or Linux ARM64 builds. x64 Windows runs under emulation on ARM Windows.

<p align="center">
  <img src="docs/images/banner.svg" alt="Vedora Pro. Read. View. Explore. An animated page where a price is retyped and a signature is drawn." width="100%">
</p>

<p align="center">
  <b>Edit the PDF itself, on your own device.</b><br>
  Free for Windows, Linux and Android. Your files are never uploaded.
</p>

<p align="center">
  <a href="../../releases/latest"><b>Download</b></a> &nbsp;·&nbsp;
  <a href="https://buymeacoffee.com/yovaraj">Buy me a coffee</a> &nbsp;·&nbsp;
  <a href="https://www.linkedin.com/in/yovaraj">Yova on LinkedIn</a>
</p>

## See it work

Click a line, retype it and save. This is the real app, editing a contract.

<p align="center">
  <img src="docs/images/edit-demo.gif" alt="A screen recording of Vedora Pro: the edit tool is chosen, the heading of a contract is clicked and retyped, and the page updates." width="820">
</p>

## What it does

| | |
|---|---|
| **Edit** | Change the text and images already in a PDF, or add notes, highlights, drawings and stamps |
| **Organize** | Merge, split, reorder, rotate, crop and number pages |
| **Sign** | Draw a signature, fill in forms, or sign with a certificate |
| **Protect** | Lock with a password, or redact so the text is really gone |
| **Convert** | Export to Word, Markdown, HTML or images, and turn images and Word files into PDF |
| **Check** | Compress, compare two versions, and check a file before printing |
| **Snip** | Copy any part of a page as a sharp picture, up to 600 dpi (Windows and Linux) |

It speaks 18 languages and has dark and light themes. Scanning and text recognition (OCR) are only on Windows and Linux.
On Linux, OCR uses Tesseract if it is installed.

<p align="center">
  <img src="docs/images/app-organize.webp" alt="The Organize Pages screen with three pages that can be dragged into a new order." width="820">
</p>

## Downloads

All files are on the [releases page](../../releases/latest).

| System | Installer | Portable |
|---|---|---|
| Windows 10 or 11, 64-bit | `...-windows-x64-setup`, an `.exe` or a `.zip` | `...-windows-x64-portable`, an `.exe` or a `.zip` |
| Linux, 64-bit | `...-linux-x64.deb` or `.rpm` | `...-linux-x64-portable.tar.xz`, or `.AppImage` (large, brings everything with it) |
| Android 10 or later | `...-android-arm64.apk` | |

Files for the app stores: `...-google-play.aab` and `...-microsoft-store.msix`.

## Build the downloads on GitHub

1. Open the **Actions** tab and choose **Build Vedora Pro**.
2. Press **Run workflow**. It builds every version on GitHub's computers.
3. When it is done, open the run. The files are at the bottom, under **Artifacts**.

To publish a public release instead, create a release with a tag such as `v1.0.10`. The files are added to it.

**Android signing.** Android only accepts an update signed with the same key as the first version. Add two repository
secrets under **Settings > Secrets and variables > Actions**: `VEDORA_KEYSTORE_BASE64` (the key file, base64-encoded) and
`VEDORA_KEYSTORE_PASSWORD`. Never upload the key file itself. Without them the APK still installs, but each build has a
different signature.

**Microsoft Store.** `packaging/msix/identity.json` holds the three values from **Partner Center > Vedora Pro > Product
identity**. Upload the `.msix` under **Packages**. Microsoft signs it for you.

## Build on your own computer

You need [Rust](https://rustup.rs), [Trunk](https://trunkrs.dev) 0.22 and the Tauri CLI 2.13, plus
[Tauri's system requirements](https://tauri.app/start/prerequisites/).

```sh
rustup target add wasm32-unknown-unknown
cd apps/desktop/src-tauri
cargo tauri build                                    # Windows or Linux

bash ../../../scripts/prepare-android.sh             # Android, once
cargo tauri android build --apk --target aarch64
```

## Where things are

| Folder | Contents |
|---|---|
| `crates/pdf-core` | The PDF engine (Rust) |
| `vendor` | Two parts of the PDF engine with small additions, see `vendor/README.md` |
| `apps/desktop/src-ui` | The screens (Rust, compiled to WebAssembly) |
| `apps/desktop/src-tauri` | The Windows, Linux and Android app around them |
| `apps/desktop/src-tauri/android` | Android-only parts (Kotlin) |
| `apps/desktop/brand.rs` | Name, author and links shown in the app |
| `packaging/msix` | Name, icons and settings for the Microsoft Store package |
| `apps/cli` | Optional command-line tool |

## Privacy

Vedora Pro has no account, no adverts and no tracking, and it does not send your files anywhere. It opens a web page only
when you press a link in the About screen.

## Licence

MIT, see [LICENSE](LICENSE). It carries Paperbat's copyright notice, which must stay in every copy.
Other components are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

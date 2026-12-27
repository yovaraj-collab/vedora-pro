# Changelog

All notable changes to Vedora Pro, newest first.

## 1.0.5 (27 December 2026)

For Windows and Linux.

### Added
- Snip to Clipboard: press C, or click the scissors in the toolbar, and drag a box on a page. That part is copied as a sharp picture, ready to paste into another program. It is drawn from the PDF itself at 300 or 600 dpi, whatever the zoom, and can also be saved as a PNG file.

### Fixed
- A page keeps its shape while it is rotated but not applied yet. It was drawn stretched.
- An image pasted on a later page lands in view. It was placed at the bottom of the page.

## 1.0.4 (27 December 2026)

For Windows, Linux and Android. Windows and Linux also get everything from 1.0.2 and 1.0.3.

### Changed
- The home menu and the signature window say "device" instead of "computer", in all languages, so they also fit phones.

## 1.0.3 (27 December 2026)

Released for Android only.

### Fixed
- Pages are sharp on phones and other high-density screens. They were drawn at a lower resolution and stretched.

### Changed
- Pages are prepared for the screen faster.

## 1.0.2 (27 December 2026)

Released for Android only.

### Fixed
- Pinching to zoom a document no longer zooms the whole app window with it.

## 1.0.1 (27 December 2026)

### Fixed
- Retyping a line no longer garbles it in PDFs that store only the letters they use. This affected some PDFs made by
  Chrome and by programs such as Inkscape.
- A long heading on the left margin stays in place when you edit it.
- The edit box always opens with its Apply button in view.

### Added
- Support for Android phones with 16 KB memory pages, which Google Play requires.
- Packages for Google Play (`.aab`) and the Microsoft Store (`.msix`).

## 1.0.0 (26 December 2026)

First release of Vedora Pro, based on [Paperbat](https://github.com/TargetZero1/paperbat) 1.1.5.

### Added
- Vedora Pro name, icon and colours, and an About screen with the author, support link and licence.
- An Android app that opens files from other apps, saves back to the original file, prints, and has a phone layout.
- Installer and portable versions for Windows and Linux.

### Changed
- Smaller downloads for Windows and Linux than Paperbat 1.1.5.

### Removed
- Paperbat's self-updater, because it would have installed Paperbat over Vedora Pro.

Changes made before Vedora Pro are in [Paperbat's own changelog](docs/UPSTREAM-CHANGELOG.md).

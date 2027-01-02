# Changelog

All notable changes to Vedora Pro, newest first.

## 1.0.10 (2 January 2027)

For Windows, Linux and Android.

### Fixed
- The Pages panel showed a line of program code under every page, and its button for moving a page down did nothing.
- All tools showed the name of a temporary copy after an edit. It shows the name of your file again.

### Added
- Windows: a package for the Microsoft Store.

## 1.0.9 (31 December 2026)

For Android.

### Added
- Share button: send the open PDF to another app, such as email, a messenger or cloud storage, with the share screen of Android. It is sent under its own file name, with your latest changes, also when they aren't saved yet.
- Several PDFs shared to Vedora Pro at once all open. Before, only single ones did.

### Changed
- A second PDF opens on its first page. It took over the scroll position of the first. Going back to a tab shows the place where you left it.

## 1.0.8 (30 December 2026)

For Windows and Linux.

### Added
- At the first start, Vedora Pro asks whether it should be your default PDF app. It asks only once. Windows then opens its settings, where you confirm the choice. You can still change it later from the menu.
- PDF files have an icon of their own: a page with the small Vedora Pro logo in the corner. It shows on Windows once Vedora Pro is the default PDF app. Many Linux desktops keep the icon of their own theme.

### Changed
- Every PDF opens at 100%, on its first page. It opened at 120%, and a second PDF took over the zoom and the scroll position of the first. Going back to a tab shows it as you left it.
- 100% is the real size now, the same as in Edge and Chrome. Pages were a quarter smaller at 100% before.

### Fixed
- Enter presses the selected button in a dialog. It scrolled the pages behind it.
- Linux: the portable versions can be set as the default PDF app.
- Windows: the version for the Microsoft Store opens its own page in the default apps settings.

## 1.0.7 (28 December 2026)

For Android, Windows and Linux. Windows and Linux also get everything from 1.0.6.

### Fixed
- Pinching to zoom holds the page under your fingers. The spot between the two fingers stays there while you zoom, and the page follows when you move both fingers. Before, the page drifted away.
- Linux: a pinch on a touchpad zooms the page at the pointer. It enlarged the whole window.
- Windows: pinches on a touchpad are now passed on to the page.
- Ctrl and the mouse wheel zoom at the pointer. The zoom buttons and keys keep the middle of the window in place.
- Zooming with Ctrl over a menu or panel no longer changes the size of the whole app.

## 1.0.6 (27 December 2026)

Released for Android only.

### Fixed
- Text is no longer missing when its font isn't stored in the PDF. Chinese, Japanese, Korean, Hebrew and other scripts, and letters such as ě, ł and ą, are now drawn with the fonts of the device.
- Marks that a PDF describes without a picture of them are shown: squares, circles, lines, arrows, polygons, drawings, highlights, underlines, strikethroughs and text boxes. They were left out.
- PDFs with the new Brotli compression open and show their pages.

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

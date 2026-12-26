# Changelog

## 1.0.1

- Fixed: retyping a line could garble it when the PDF holds only the letters it uses. This affected PDFs with
  Type 3 fonts, which Chrome sometimes makes, and PDFs from programs such as Inkscape
- Fixed: a long heading on the left margin moved sideways when edited
- Fixed: the edit box could open with its Apply button below the edge of the window
- Android: works on phones with 16 KB memory pages, which Google Play requires
- Store packages: an .aab for Google Play and an .msix for the Microsoft Store

## 1.0.0

First Vedora Pro release, based on Paperbat 1.1.5.

- Vedora Pro name, icon, colours and an About screen with the author, support link and licence
- Android app: opens files from other apps, saves back to the original file, prints, and has a phone layout
- Portable and installer versions for Windows and Linux
- Smaller builds. The self-updater is gone, because it would have installed Paperbat over Vedora Pro

Paperbat's own history is in [docs/UPSTREAM-CHANGELOG.md](docs/UPSTREAM-CHANGELOG.md).

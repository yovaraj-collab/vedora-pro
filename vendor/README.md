# Changed copies of two libraries

Both are from [hayro](https://github.com/LaurenzV/hayro) by Laurenz Stampfl and contributors, under
Apache-2.0 or MIT (the license files are in each folder). `Cargo.toml` in the main folder uses them
in place of the published versions. The changes for Vedora Pro are marked with "Vedora Pro" in the
code:

| Folder | Published version | Added for Vedora Pro |
| --- | --- | --- |
| `hayro-font` | 0.6.0 | A character that the built-in replacement fonts lack can come from another font (`FontQuery::Character`). Variable fonts are set to the right weight. |
| `hayro-interpret` | 0.10.0 | Text asks for such a character. Annotations without an appearance stream are drawn (`src/interpret/annotation.rs`). |

To update: copy the new version here, then apply the changes again. If hayro gains these features,
delete the folder and the `[patch.crates-io]` part of the main `Cargo.toml`.

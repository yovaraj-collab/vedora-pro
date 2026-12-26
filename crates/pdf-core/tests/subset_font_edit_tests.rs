//! Editing text whose embedded font holds only the letters already on the page.

use pdf_core::{EditableTextBlock, TextEditStyle, edit_text_block_styled, inspect_page_elements};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn block(path: &Path, text: &str) -> EditableTextBlock {
    inspect_page_elements(path, 1)
        .expect("inspect page")
        .text_blocks
        .into_iter()
        .find(|b| b.text == text)
        .unwrap_or_else(|| panic!("no line reads {text:?}"))
}

/// Edit one line and return it as read back from the saved file.
fn edit(source: &str, old: &str, new: &str) -> (EditableTextBlock, EditableTextBlock) {
    let input = fixture(source);
    let output = std::env::temp_dir().join(format!(
        "vedora-subset-{}-{}-{source}",
        std::process::id(),
        new.len()
    ));
    let before = block(&input, old);
    edit_text_block_styled(&input, 1, before.op_index, new, &TextEditStyle::default(), &output)
        .expect("edit line");
    let after = block(&output, new);
    let _ = std::fs::remove_file(output);
    (before, after)
}

#[test]
fn type3_text_keeps_its_size_and_place() {
    let (before, after) = edit(
        "chrome-type3.pdf",
        "Design services agreement",
        "Website design agreement 2027",
    );
    assert!((before.font_size - 33.0).abs() < 0.2, "size {}", before.font_size);
    assert!((after.font_size - before.font_size).abs() < 0.2);
    assert!((after.x - before.x).abs() < 0.005, "the line moved sideways");
    assert_ne!(after.font_name, before.font_name, "Type 3 glyphs cannot spell new text");
}

#[test]
fn letters_missing_from_a_subset_use_another_font() {
    for line in ["Design services", "Concept notes"] {
        let (before, after) = edit("cairo-subset.pdf", line, "WXYZ quick job 789");
        assert_ne!(after.font_key, before.font_key, "{line}: the subset has no such letters");
    }
}

#[test]
fn letters_present_in_a_subset_keep_the_original_font() {
    let (before, after) = edit("cairo-subset.pdf", "Design services", "vices signed");
    assert_eq!(after.font_name, before.font_name);
}

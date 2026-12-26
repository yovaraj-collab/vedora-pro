//! Product identity shared by the native shell and the UI.
//! Change a name or link here and every platform picks it up.
#![allow(dead_code)]

pub const APP_NAME: &str = "Vedora Pro";
pub const TAGLINE: &str = "Read. View. Explore.";
pub const AUTHOR_NAME: &str = "Yova";
pub const UPSTREAM_NAME: &str = "Paperbat";
pub const UPSTREAM_COPYRIGHT: &str =
    "Copyright (c) 2026 Vijay Brara (TargetZero1) and Paperbat Contributors";

/// Links the app may open, by id. The native shell opens nothing else.
pub const LINKS: &[(&str, &str)] = &[
    ("author", "https://www.linkedin.com/in/yovaraj"),
    ("coffee", "https://buymeacoffee.com/yovaraj"),
    ("upstream", "https://github.com/TargetZero1/paperbat"),
];

pub fn link(id: &str) -> Option<&'static str> {
    LINKS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, url)| *url)
}

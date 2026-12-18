//! `embed/` builds against the nsh commit the library builds against.
//!
//! It is a workspace of its own, so `[patch.crates-io]` of the library's
//! manifest does not reach it: it names the commit again, and a runtime built
//! from another commit than the library was tested with would go unnoticed.

use std::collections::BTreeSet;

/// The commits a manifest takes nsh's crates from.
fn nsh_revisions(manifest: &str) -> BTreeSet<&str> {
    manifest
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter(|line| line.contains(r#"git = "https://github.com/longbridge/nsh""#))
        .map(|line| {
            let rev = line
                .split_once(r#"rev = ""#)
                .unwrap_or_else(|| panic!("an nsh dependency without a rev: {line}"))
                .1;
            &rev[..rev.find('"').unwrap()]
        })
        .collect()
}

#[test]
fn embed_builds_against_the_librarys_nsh_commit() {
    let library = nsh_revisions(include_str!("../Cargo.toml"));
    let embed = nsh_revisions(include_str!("../embed/Cargo.toml"));
    assert_eq!(
        embed, library,
        "embed/Cargo.toml and Cargo.toml name different nsh commits: move embed/ to the \
         library's (embed/README.md, \"Moving to another NSH\")"
    );
}

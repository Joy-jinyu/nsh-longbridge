//! The agent skill in `skills/nsh-longbridge/`: its references are generated
//! from the docs, so they cannot drift from the specs; every component has
//! one; and its links resolve inside the installed skill, which holds only
//! `skills/nsh-longbridge/`.
//!
//! `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill` rewrites the generated
//! references instead of checking them.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

/// The skill's directory, as installed.
const SKILL: &str = "skills/nsh-longbridge";

/// Where a link to a document the skill does not hold goes.
const REPO: &str = "https://github.com/longbridge/nsh-longbridge/blob/main/";

/// The sections of a component's spec its reference keeps: what an app
/// needs to choose and use it. The others (Built on, Variants and sizes,
/// States, Tokens, NSH gaps, Decisions, …) are the design behind it, linked.
const SPEC_SECTIONS: &[&str] = &["Usage", "When not to use", "API", "Examples"];

/// Subsections of a kept section that are about this repository (its
/// gallery app), not about an app's use: dropped, matched by their start.
const REPO_SUBSECTIONS: &[&str] = &["The gallery"];

/// The sections of `docs/tokens.md` that `theming.md` keeps: what an app
/// sets. The rest is how the library declares and resolves its tokens.
const THEMING_SECTIONS: &[&str] = &[
    "What NSH provides (the constraints)",
    "Three tiers",
    "Scopes",
    "Theme files",
    "Host conventions",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn writing() -> bool {
    std::env::var_os("NSH_LONGBRIDGE_WRITE").is_some()
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn header(source: &str) -> String {
    format!(
        "<!-- Generated from {source} by `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`: \
         edit that file, not this one. -->\n\n"
    )
}

/// Each line of `text`, and whether it is inside a fenced code block (the
/// fences included).
fn lines_in_code(text: &str) -> Vec<(&str, bool)> {
    mark_code(text.lines())
}

fn mark_code<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<(&'a str, bool)> {
    let mut fenced = false;
    lines
        .map(|line| {
            let fence = line.trim_start().starts_with("```");
            let code = fenced || fence;
            if fence {
                fenced = !fenced;
            }
            (line, code)
        })
        .collect()
}

/// The level and text of a heading line.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|&c| c == '#').count();
    (1..=6)
        .contains(&level)
        .then(|| line[level..].strip_prefix(' '))
        .flatten()
        .map(|text| (level, text.trim()))
}

/// GitHub's anchor for a heading: lower case, punctuation dropped, spaces
/// as hyphens.
fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// The anchors of a document's headings, a repeated one numbered as GitHub
/// does.
fn anchors(text: &str) -> BTreeSet<String> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for (line, code) in lines_in_code(text) {
        let Some((_, title)) = heading(line).filter(|_| !code) else {
            continue;
        };
        let base = slug(title);
        let n = seen.entry(base.clone()).or_default();
        out.insert(if *n == 0 {
            base.clone()
        } else {
            format!("{base}-{n}")
        });
        *n += 1;
    }
    out
}

/// A document split at its `##` headings: the text before the first (its
/// title and introduction), then each section with its heading's text.
struct Doc<'a> {
    title: &'a str,
    intro: Vec<&'a str>,
    sections: Vec<(&'a str, Vec<&'a str>)>,
}

fn split(text: &str) -> Doc<'_> {
    let mut doc = Doc {
        title: "",
        intro: Vec::new(),
        sections: Vec::new(),
    };
    for (line, code) in lines_in_code(text) {
        match heading(line).filter(|_| !code) {
            Some((1, title)) if doc.title.is_empty() => doc.title = title,
            Some((2, title)) => doc.sections.push((title, vec![line])),
            _ => match doc.sections.last_mut() {
                Some((_, body)) => body.push(line),
                None => doc.intro.push(line),
            },
        }
    }
    doc
}

/// `lines` without the subsections whose heading starts with one of
/// `dropped`, each up to the next heading of its level or above.
fn without_subsections<'a>(lines: &[&'a str], dropped: &[&str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut skipping: Option<usize> = None;
    for (line, code) in mark_code(lines.iter().copied()) {
        if let Some((level, title)) = heading(line).filter(|_| !code) {
            if skipping.is_some_and(|l| level <= l) {
                skipping = None;
            }
            if skipping.is_none() && dropped.iter().any(|d| title.starts_with(d)) {
                skipping = Some(level);
            }
        }
        if skipping.is_none() {
            out.push(line);
        }
    }
    out
}

/// `lines` without their leading and trailing blank lines, as one block.
fn block(lines: &[&str]) -> String {
    let mut end = lines.len();
    while end > 0 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    let mut start = 0;
    while start < end && lines[start].trim().is_empty() {
        start += 1;
    }
    lines[start..end].join("\n")
}

/// The token names of the generated token tables in a spec.
fn token_names(spec: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut inside = false;
    for line in spec.lines() {
        if line.starts_with("<!-- tokens:") {
            inside = true;
        } else if line.starts_with("<!-- /tokens -->") {
            inside = false;
        } else if inside && let Some(rest) = line.strip_prefix("| `") {
            let name = rest.split('`').next().unwrap().to_owned();
            if !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// A row of the component index: its spec's file name and the names in its
/// first cell.
struct Row {
    file: String,
    names: Vec<String>,
}

fn index() -> Vec<Row> {
    let mut out = Vec::new();
    for line in read("docs/components/README.md").lines() {
        let Some(first) = line
            .strip_prefix("| [")
            .map(|l| l.split('|').next().unwrap())
        else {
            continue;
        };
        let file = first
            .split("](")
            .nth(1)
            .and_then(|f| f.split(')').next())
            .expect("an index row links its spec");
        let names = first
            .split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect();
        out.push(Row {
            file: file.to_owned(),
            names,
        });
    }
    assert!(
        !out.is_empty(),
        "docs/components/README.md has no index rows"
    );
    out
}

/// A component spec's reference: its title, the kept sections and its
/// token names.
fn spec_reference(file: &str) -> String {
    let source = format!("docs/components/{file}");
    let text = read(&source);
    let doc = split(&text);
    assert!(!doc.title.is_empty(), "{source} has no title");
    let mut out = header(&source);
    out.push_str(&format!("# {}\n", doc.title));
    let mut kept = 0;
    for (title, lines) in &doc.sections {
        if !SPEC_SECTIONS.contains(title) {
            continue;
        }
        kept += 1;
        out.push('\n');
        out.push_str(&block(&without_subsections(lines, REPO_SUBSECTIONS)));
        out.push('\n');
    }
    assert!(
        doc.sections.iter().any(|(t, _)| *t == "API"),
        "{source} has no `## API` section: the skill's reference would have no API"
    );
    assert!(kept > 1, "{source} has none of {SPEC_SECTIONS:?} but API");
    let tokens = token_names(&text);
    if !tokens.is_empty() {
        let names: Vec<String> = tokens.iter().map(|t| format!("`{t}`")).collect();
        out.push_str(&format!(
            "\n## Tokens\n\nWhat a theme file or a `ThemeScope` can set for it (types, derived defaults and values in \
             the full spec; how tokens work in [Theming](../tokens.md)): {}.\n",
            names.join(", ")
        ));
    }
    out.push_str(&format!(
        "\n## Full spec\n\n[{source}]({REPO}{source}) also has how it is built on `nsh/base`, its variants, sizes, \
         states, accessibility, tokens, NSH gaps and design decisions.\n"
    ));
    out
}

/// The component index, from `docs/components/README.md`'s table.
fn components_reference() -> String {
    let source = "docs/components/README.md";
    let text = read(source);
    let doc = split(&text);
    let mut out = header(source);
    out.push_str(&format!(
        "# {}\n\nFind a component by what it is for, and what to use instead; each name links to its reference.\n\n",
        doc.title
    ));
    for line in text.lines().filter(|l| l.starts_with('|')) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// What an app sets of the tokens, from `docs/tokens.md`.
fn theming_reference() -> String {
    let source = "docs/tokens.md";
    let text = read(source);
    let doc = split(&text);
    let mut out = header(source);
    out.push_str(&format!("# {}\n", doc.title));
    let intro = block(&doc.intro);
    if !intro.is_empty() {
        out.push('\n');
        out.push_str(&intro);
        out.push('\n');
    }
    for wanted in THEMING_SECTIONS {
        let (_, lines) = doc
            .sections
            .iter()
            .find(|(t, _)| t == wanted)
            .unwrap_or_else(|| panic!("{source} has no `## {wanted}`: update THEMING_SECTIONS"));
        out.push('\n');
        out.push_str(&block(lines));
        out.push('\n');
    }
    out.push_str(&format!(
        "\nHow a read resolves and how the library declares its tokens: [{source}]({REPO}{source}).\n"
    ));
    out
}

/// A relative `path` with `.` and `..` resolved, `/`-separated; `None`
/// when it leaves the directory it is relative to, or is not relative.
fn normalize(path: &Path) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(p) => parts.push(p.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.join("/"))
}

/// Calls `f` with each link target outside code, and puts back what it
/// returns.
fn map_links(text: &str, mut f: impl FnMut(&str) -> String) -> String {
    let mut out = String::new();
    for (line, code) in lines_in_code(text) {
        if code {
            out.push_str(line);
        } else {
            let mut rest = line;
            while let Some(at) = rest.find("](") {
                out.push_str(&rest[..at + 2]);
                rest = &rest[at + 2..];
                let end = rest.find(')').unwrap_or(rest.len());
                out.push_str(&f(&rest[..end]));
                rest = &rest[end..];
            }
            out.push_str(rest);
        }
        out.push('\n');
    }
    out
}

fn external(target: &str) -> bool {
    target.starts_with("https://") || target.starts_with("http://") || target.starts_with("mailto:")
}

/// Every generated reference: its file name in `references/`, its source
/// and its text, with links to what the skill holds kept and others made
/// links to the repository.
fn references() -> BTreeMap<String, String> {
    let mut made: Vec<(String, String, String)> = vec![
        (
            "components.md".into(),
            "docs/components/README.md".into(),
            components_reference(),
        ),
        (
            "theming.md".into(),
            "docs/tokens.md".into(),
            theming_reference(),
        ),
    ];
    for row in index() {
        made.push((
            row.file.clone(),
            format!("docs/components/{}", row.file),
            spec_reference(&row.file),
        ));
    }
    let held: BTreeMap<String, (String, BTreeSet<String>)> = made
        .iter()
        .map(|(name, source, text)| (source.clone(), (name.clone(), anchors(text))))
        .collect();
    let mut out = BTreeMap::new();
    for (name, source, text) in &made {
        let dir = Path::new(source).parent().unwrap();
        let text = map_links(text, |target| {
            if external(target) {
                return target.to_owned();
            }
            let (path, anchor) = match target.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (target, None),
            };
            let resolved = if path.is_empty() {
                source.clone()
            } else {
                normalize(&dir.join(path))
                    .unwrap_or_else(|| panic!("{source}: a link leaves the repository: {target}"))
            };
            let fragment = anchor.map(|a| format!("#{a}")).unwrap_or_default();
            match held.get(&resolved) {
                Some((file, anchors)) if anchor.is_none_or(|a| anchors.contains(a)) => {
                    if file == name {
                        fragment
                    } else {
                        format!("{file}{fragment}")
                    }
                }
                _ => format!("{REPO}{resolved}{fragment}"),
            }
        });
        out.insert(name.clone(), text);
    }
    out
}

fn skill_dir() -> PathBuf {
    root().join(SKILL)
}

/// Every Markdown file of the skill.
fn skill_files() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "md") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(&skill_dir(), &mut out);
    out.sort();
    out
}

#[test]
fn the_references_are_current() {
    let dir = skill_dir().join("references");
    let references = references();
    if writing() {
        std::fs::create_dir_all(&dir).unwrap();
    }
    let mut stale = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !references.contains_key(&name) {
            if writing() {
                std::fs::remove_file(&path).unwrap();
            } else {
                stale.push(name);
            }
        }
    }
    assert!(
        stale.is_empty(),
        "{SKILL}/references/ has files no doc generates: {stale:?}; run `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`"
    );
    let mut outdated = Vec::new();
    for (name, text) in &references {
        let path = dir.join(name);
        if writing() {
            std::fs::write(&path, text).unwrap();
        } else if std::fs::read_to_string(&path).unwrap_or_default() != *text {
            outdated.push(name.clone());
        }
    }
    assert!(
        outdated.is_empty(),
        "{SKILL}/references/ is out of date: {outdated:?}; run `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`"
    );
}

/// Every component of the index (and so every export, which `tests/api.rs`
/// ties to the index) has a reference and is named in the skill's index.
#[test]
fn every_component_has_a_reference() {
    let dir = skill_dir().join("references");
    let skill = std::fs::read_to_string(skill_dir().join("SKILL.md")).unwrap();
    let components = std::fs::read_to_string(dir.join("components.md")).unwrap_or_default();
    let mut missing = Vec::new();
    for row in index() {
        if !dir.join(&row.file).exists() {
            missing.push(format!("references/{}", row.file));
        }
        for name in &row.names {
            let named = format!("`{name}`");
            if !components.contains(&named) && !skill.contains(&named) {
                missing.push(name.clone());
            }
        }
    }
    assert!(
        missing.is_empty(),
        "not in the skill: {missing:?}; run `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`"
    );
}

#[test]
fn the_skill_has_a_name_and_a_description() {
    let skill = std::fs::read_to_string(skill_dir().join("SKILL.md")).unwrap();
    let front = skill
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .map(|(f, _)| f)
        .expect("SKILL.md starts with a `---` frontmatter block");
    let field = |key: &str| {
        front
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key}:")))
            .map(|v| v.trim().trim_matches(['\'', '"']).to_owned())
            .unwrap_or_default()
    };
    assert_eq!(field("name"), "nsh-longbridge");
    assert!(
        field("description").len() > 40,
        "SKILL.md's frontmatter needs a description"
    );
}

/// The installed skill is `skills/nsh-longbridge/` alone: a relative link
/// leaving it, or to a file or heading it does not have, is broken.
#[test]
fn links_resolve_inside_the_skill() {
    let base = skill_dir();
    let mut broken = Vec::new();
    for file in skill_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        let shown = file.strip_prefix(root()).unwrap().display().to_string();
        let _ = map_links(&text, |target| {
            if external(target) {
                return target.to_owned();
            }
            let (path, anchor) = match target.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (target, None),
            };
            let here = file.strip_prefix(&base).unwrap();
            let resolved = if path.is_empty() {
                Some(file.clone())
            } else {
                normalize(&here.parent().unwrap().join(path)).map(|p| base.join(p))
            };
            let found = resolved.is_some_and(|resolved| {
                resolved.is_file()
                    && anchor.is_none_or(|a| {
                        std::fs::read_to_string(&resolved).is_ok_and(|t| anchors(&t).contains(a))
                    })
            });
            if !found {
                broken.push(format!("{shown}: {target}"));
            }
            target.to_owned()
        });
    }
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

#[test]
fn the_helpers_read_markdown() {
    assert_eq!(slug("Inside an `InputGroup`"), "inside-an-inputgroup");
    assert_eq!(slug("A row's content"), "a-rows-content");
    assert_eq!(
        slug("1. Seeds: a few knobs that move everything"),
        "1-seeds-a-few-knobs-that-move-everything"
    );
    let doc = "# T\n\nintro\n\n## A\n\n```sh\n## not a heading\n```\n\n### The gallery\n\nx\n\n### Kept\n\ny\n\n## B\n";
    let split = split(doc);
    assert_eq!(split.title, "T");
    assert_eq!(
        split.sections.iter().map(|(t, _)| *t).collect::<Vec<_>>(),
        ["A", "B"]
    );
    let a = without_subsections(&split.sections[0].1, REPO_SUBSECTIONS).join("\n");
    assert!(a.contains("## not a heading") && a.contains("### Kept") && !a.contains("gallery"));
    assert_eq!(
        normalize(Path::new("docs/components/../tokens.md")).as_deref(),
        Some("docs/tokens.md")
    );
    assert_eq!(
        normalize(Path::new("references/../../docs/tokens.md")),
        None
    );
    let linked = map_links("[a](b.md) `x` [c](#d)\n```\n[e](f)\n```\n", |t| {
        t.to_uppercase()
    });
    assert_eq!(linked, "[a](B.MD) `x` [c](#D)\n```\n[e](f)\n```\n");
}

/// Where `llms.txt` goes: the website's root. `llms-full.txt`, every
/// reference in one file, is made when the site is built
/// (`website/scripts/llms-full.mjs`), not kept in the repository.
const LLMS: &str = "website/public";

/// The files the site serves, raw, for links from `llms.txt`.
const RAW: &str = "https://raw.githubusercontent.com/longbridge/nsh-longbridge/main/";

/// `llms.txt` (llmstxt.org): what the library is, how an agent gets it, and
/// a link to each component's reference with what it is for.
fn llms_txt() -> String {
    let rows: Vec<(String, String, String)> =
        read("skills/nsh-longbridge/references/components.md")
            .lines()
            .filter_map(|line| {
                let cells: Vec<&str> = line.strip_prefix("| [`")?.split(" | ").collect();
                let (name, rest) = cells[0].split_once("`](")?;
                let file = rest.split(')').next()?;
                Some((name.to_owned(), file.to_owned(), cells.get(1)?.to_string()))
            })
            .collect();
    assert!(!rows.is_empty(), "components.md has no rows");
    let mut short = String::from(
        "# nsh-longbridge\n\n\
         > A component library for NSH apps: a neutral, token-customizable look on nsh/base's behavior, one Rust \
         implementation for TSX and Rust apps.\n\n\
         Install: `nsh add github:longbridge/nsh-longbridge` (TSX), or the `nsh-longbridge` crate from \
         https://github.com/longbridge/nsh-longbridge (Rust). Coding agents: `npx skills add longbridge/nsh-longbridge` \
         installs the skill; the MCP server (`npx -y github:longbridge/nsh-longbridge`) serves the same references on \
         demand, checks code against them, adds the library to an app and makes theme files. Never invent an API: look \
         each name up in its reference.\n\n\
         ## Docs\n\n",
    );
    short.push_str(&format!(
        "- [Rules for building with the library]({RAW}{SKILL}/SKILL.md): the library is the app's ui layer, forms, tokens, composition, tests\n\
         - [Components]({RAW}{SKILL}/references/components.md): each component by what it is for and what to use instead\n\
         - [Theming]({RAW}{SKILL}/references/theming.md): token tiers, scopes and theme files\n\n## Components\n\n"
    ));
    for (name, file, uses) in &rows {
        short.push_str(&format!(
            "- [{name}]({RAW}{SKILL}/references/{file}): {uses}\n"
        ));
    }
    short.push_str(&format!(
        "\n## Optional\n\n\
         - [Everything in one file](https://longbridge.github.io/nsh-longbridge/llms-full.txt): the rules and every reference\n\
         - [Component specs]({REPO}docs/components/README.md): each component's look, states, tokens and decisions\n\
         - [API rules]({REPO}docs/api-design.md): how the public API is named and versioned\n\
         - [Host conventions]({RAW}docs/host-conventions.json): the tokens a host sets for its platform's conventions, each value named, as JSON\n"
    ));
    // No generated-file comment: llms.txt starts with its title.
    short
}

#[test]
fn llms_txt_is_current() {
    let path = root().join(LLMS).join("llms.txt");
    let text = llms_txt();
    if writing() {
        std::fs::write(&path, &text).unwrap();
    } else {
        assert!(
            std::fs::read_to_string(&path).unwrap_or_default() == text,
            "{LLMS}/llms.txt is out of date; run `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`"
        );
    }
}

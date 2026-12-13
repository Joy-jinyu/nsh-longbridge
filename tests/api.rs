//! The public API follows `docs/api-design.md`: the rules a machine can
//! check, read from the specs the registry generates (the same ones the
//! TypeScript declarations are made from) and from the docs.
//!
//! A rule a current export breaks is listed under it as a known exception,
//! with the reason; a change to the public API is not made to pass a test
//! (`docs/api-design.md`, "Exceptions"). A new exception is a decision of
//! the pull request's review, not of its author alone.

use std::{collections::BTreeMap, path::Path, sync::Arc};

use nsh_core::element::{ComponentSpec, HOST_PROPS};

/// Exports with no row in `docs/components/README.md`, and the document
/// that specifies them instead.
const OTHER_DOCS: &[(&str, &str)] = &[("ThemeScope", "docs/tokens.md")];

/// Exports with no spec yet (rule S1).
const WITHOUT_SPEC: &[&str] = &[
    // `foundation`'s icon: documented in the specs that take an `IconName`
    // only; it needs a spec of its own.
    "Icon",
];

/// Names that break a naming rule (N1–N4), and why they stay.
const NAMES: &[(&str, &str, &str)] = &[
    (
        "Combobox",
        "showTrigger",
        "shipped before the rules: a part's visibility is named after the part",
    ),
    (
        "DialogContent",
        "showCloseButton",
        "shipped before the rules: a part's visibility is named after the part",
    ),
    (
        "SheetContent",
        "showCloseButton",
        "`DialogContent`'s name for the same \"×\", kept in the modal family (a maintainer's decision)",
    ),
    (
        "SheetContent",
        "side",
        "`nsh/base`'s `Sheet` name and type (`side: Placement`), kept as it is (A1)",
    ),
    (
        "DataTable",
        "hasMore",
        "`nsh/base`'s `DataTable` name, kept as it is",
    ),
    (
        "Button",
        "hasPopup",
        "`nsh/base`'s `Button` name (ARIA's `aria-haspopup`), kept as it is (A1)",
    ),
    (
        "AlertDialogAction",
        "hasPopup",
        "`Button`'s props: `nsh/base`'s `Button` name, kept as it is (A1)",
    ),
];

/// Value props with no controlled counterpart (rule C1), and why.
const CONTROLLED: &[(&str, &str, &str)] = &[
    (
        "DatePicker",
        "defaultTime",
        "`nsh/base`'s: the time a picked date starts with, not the initial value of a `time` prop",
    ),
    (
        "SelectionBar",
        "open",
        "the app alone opens and closes it (no user request to report); shipped before the rules",
    ),
];

/// String unions the library declares that are NSH's own types: its host
/// text field's, which `Input` and `Textarea` pass on as they are.
const NSH_TYPES: &[&str] = &["KeyboardType", "TextContentType"];

/// Library types whose string values are not camel case (rule N5), and why.
const KEBAB_VALUES: &[(&str, &str)] = &[
    ("IconName", "lucide's icon names, as apps look them up"),
    (
        "Label",
        "translation keys: kebab-case, as `docs/conventions.md` sets for keys",
    ),
    ("AutoComplete", "HTML's `autocomplete` tokens"),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn specs() -> Vec<Arc<ComponentSpec>> {
    nsh_longbridge::registry().specs()
}

fn handler(event: &str) -> String {
    let mut c = event.chars();
    let first = c.next().unwrap().to_ascii_uppercase();
    format!("on{first}{}", c.as_str())
}

fn known(list: &[(&str, &str, &str)], component: &str, name: &str) -> bool {
    list.iter().any(|(c, n, _)| *c == component && *n == name)
}

/// `AlertDialogAction` → `["alert", "dialog", "action"]`.
fn words(export: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for ch in export.chars() {
        if ch.is_ascii_uppercase() || out.is_empty() {
            out.push(String::new());
        }
        out.last_mut().unwrap().push(ch.to_ascii_lowercase());
    }
    out
}

fn camel(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase()) && chars.all(|c| c.is_ascii_alphanumeric())
}

/// The fields of an inline payload type (`{ open: boolean; reason: … }`).
fn fields(data: &str) -> Vec<&str> {
    let Some(body) = data.strip_prefix('{') else {
        return Vec::new();
    };
    body.split(';')
        .filter_map(|f| f.split(':').next())
        .map(|f| f.trim().trim_end_matches('?'))
        .filter(|f| !f.is_empty() && camel(f))
        .collect()
}

/// Each export of the component index, and its spec.
fn index() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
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
        for part in first.split('`').skip(1).step_by(2) {
            let name = part.trim_end_matches("()");
            out.insert(name.to_owned(), format!("docs/components/{file}"));
        }
    }
    out
}

/// S2 (part of it): every export is documented in TypeScript.
#[test]
fn every_export_is_documented() {
    let missing = nsh_longbridge::registry().undocumented();
    assert!(missing.is_empty(), "no doc comment: {missing:?}");
}

/// S1: every registered component is in the index, with a spec.
#[test]
fn every_component_has_a_spec() {
    let index = index();
    let mut missing = Vec::new();
    for c in specs() {
        let doc = index.get(&c.export).cloned().or_else(|| {
            OTHER_DOCS
                .iter()
                .find(|(e, _)| *e == c.export)
                .map(|(_, d)| d.to_string())
        });
        match doc {
            Some(doc) => assert!(root().join(&doc).exists(), "{}: {doc} is missing", c.export),
            None if WITHOUT_SPEC.contains(&c.export.as_str()) => {}
            None => missing.push(c.export.clone()),
        }
    }
    assert!(
        missing.is_empty(),
        "not in docs/components/README.md: {missing:?}"
    );
}

/// S2: every prop, event and ref method is named in its spec. A component
/// whose props and events are another's (`AlertDialogAction` takes
/// `Button`'s) is covered by that one's spec too.
#[test]
fn every_prop_event_and_method_is_in_its_spec() {
    let index = index();
    let specs = specs();
    let signature = |c: &ComponentSpec| {
        (
            c.props.iter().map(|p| p.name).collect::<Vec<_>>(),
            c.events.iter().map(|e| e.name).collect::<Vec<_>>(),
        )
    };
    let mut missing = Vec::new();
    for c in &specs {
        let Some(own) = index.get(&c.export) else {
            continue;
        };
        let mut text = read(own);
        for other in specs.iter().filter(|o| o.export != c.export) {
            if signature(other) == signature(c)
                && let Some(doc) = index.get(&other.export)
            {
                text.push_str(&read(doc));
            }
        }
        let named = |name: &str| {
            ['`', ' ', '/', '=', '(', '?']
                .iter()
                .any(|end| text.contains(&format!("`{name}{end}")))
        };
        for p in &c.props {
            if !named(p.name) {
                missing.push(format!("{}.{} ({own})", c.export, p.name));
            }
        }
        for e in &c.events {
            if !text.contains(&handler(e.name)) {
                missing.push(format!("{}.{} ({own})", c.export, handler(e.name)));
            }
        }
        for m in &c.methods {
            if !text.contains(m.name) {
                missing.push(format!("{}.{}() ({own})", c.export, m.name));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "not in the spec:\n{}",
        missing.join("\n")
    );
}

/// N1–N4: the names of props and events.
#[test]
fn names_follow_the_rules() {
    const BOOLEAN_PREFIXES: &[&str] = &["is", "has", "show", "shows"];
    const SUFFIXES: &[&str] = &[
        "Shown",
        "Hidden",
        "Enabled",
        "Component",
        "Request",
        "Semantics",
    ];
    const WORDS: &[&str] = &[
        "readOnly",
        "visible",
        "source",
        "uri",
        "position",
        "side",
        "anchor",
        "location",
        "semantics",
        "onRequestClose",
    ];
    let mut wrong = Vec::new();
    for c in specs() {
        for p in &c.props {
            let name = p.name;
            if known(NAMES, &c.export, name) {
                continue;
            }
            let base = name.strip_suffix("TestID").unwrap_or(name);
            if !camel(base) || name.ends_with("TestId") {
                wrong.push(format!("{}.{name}: not camelCase", c.export));
            }
            for prefix in BOOLEAN_PREFIXES {
                if name
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with(|ch: char| ch.is_ascii_uppercase()))
                {
                    wrong.push(format!("{}.{name}: `{prefix}…` prefix", c.export));
                }
            }
            for suffix in SUFFIXES {
                if name.ends_with(suffix) {
                    wrong.push(format!("{}.{name}: `…{suffix}` suffix", c.export));
                }
            }
            if WORDS.contains(&name) || name.contains("readOnly") || name.contains("Percent") {
                wrong.push(format!("{}.{name}: a word the rules replace", c.export));
            }
            if name.len() > 2
                && name.starts_with("on")
                && name[2..].starts_with(|ch: char| ch.is_ascii_uppercase())
            {
                wrong.push(format!("{}.{name}: a handler as a prop", c.export));
            }
        }
        for e in &c.events {
            let name = e.name;
            let lower = name.to_ascii_lowercase();
            if !camel(name) {
                wrong.push(format!("{}.{}: not camelCase", c.export, handler(name)));
            }
            if name.ends_with("ed") {
                wrong.push(format!("{}.{}: past tense", c.export, handler(name)));
            }
            if name.contains("Begin") || name.starts_with("begin") {
                wrong.push(format!(
                    "{}.{}: `Start`, not `Begin`",
                    c.export,
                    handler(name)
                ));
            }
            if name.ends_with("Request") || name.ends_with("Info") {
                wrong.push(format!(
                    "{}.{}: named after the act",
                    c.export,
                    handler(name)
                ));
            }
            if lower.contains("click") || lower.contains("hoverin") || lower.contains("hoverout") {
                wrong.push(format!(
                    "{}.{}: NSH's word instead",
                    c.export,
                    handler(name)
                ));
            }
        }
        for m in &c.methods {
            if !camel(m.name) {
                wrong.push(format!("{}.{}(): not camelCase", c.export, m.name));
            }
        }
    }
    assert!(wrong.is_empty(), "names:\n{}", wrong.join("\n"));
}

/// E1: an event passes nothing or one object: an inline object, or an
/// interface of its own (`#[args(event)]`), never a bare value.
#[test]
fn payloads_are_objects() {
    let declarations = nsh_core::element::declarations(&nsh_longbridge::registry(), &[]);
    let mut wrong = Vec::new();
    for c in specs() {
        for e in &c.events {
            let data = e.data.as_str();
            let ok = data == "void"
                || data.starts_with('{')
                || declarations.contains(&format!("export interface {data} "));
            if !ok {
                wrong.push(format!("{}.{}: {data}", c.export, handler(e.name)));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "payloads that are not objects:\n{}",
        wrong.join("\n")
    );
}

/// C1–C3: controlled values, their defaults and their events.
#[test]
fn controlled_values_pair_up() {
    let mut wrong = Vec::new();
    for c in specs() {
        let prop = |name: &str| c.props.iter().any(|p| p.name == name);
        let event = |name: &str| c.events.iter().find(|e| e.name == name);
        // C1: `defaultX` is the uncontrolled start of a controlled `x`,
        // which an event reports.
        for p in c.props.iter().filter(|p| p.name.starts_with("default")) {
            if known(CONTROLLED, &c.export, p.name) {
                continue;
            }
            let rest = &p.name["default".len()..];
            let value = format!("{}{}", rest[..1].to_ascii_lowercase(), &rest[1..]);
            let reported = event(&format!("{value}Change")).is_some()
                || event("change").is_some_and(|e| fields(&e.data).contains(&value.as_str()));
            if !prop(&value) || !reported {
                wrong.push(format!(
                    "{}.{}: no `{value}` reported by an event",
                    c.export, p.name
                ));
            }
        }
        // C2: `open` is reported by `onOpenChange({ open, reason })`.
        if prop("open") && !known(CONTROLLED, &c.export, "open") {
            match event("openChange") {
                Some(e) if e.data == "{ open: boolean; reason: OpenChangeReason }" => {}
                _ => wrong.push(format!(
                    "{}.open: no `onOpenChange({{ open, reason }})`",
                    c.export
                )),
            }
        }
        // C3: `on<X>Change` of a prop `x` reports it as `x`; `onChange`
        // reports a prop.
        for e in &c.events {
            if let Some(value) = e.name.strip_suffix("Change")
                && !value.is_empty()
                && prop(value)
                && fields(&e.data).first() != Some(&value)
            {
                wrong.push(format!(
                    "{}.{}: reports {} instead of `{value}`",
                    c.export,
                    handler(e.name),
                    e.data
                ));
            }
            if e.name == "change" && !fields(&e.data).iter().any(|f| prop(f)) {
                wrong.push(format!(
                    "{}.onChange: {} names none of its props",
                    c.export, e.data
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "controlled values:\n{}", wrong.join("\n"));
}

/// P1: a part takes a class and a style, never one of them; so does a
/// component that declares its own `class` / `style`.
#[test]
fn parts_pair_class_and_style() {
    let mut wrong = Vec::new();
    for c in specs() {
        let has = |name: &str| c.props.iter().any(|p| p.name == name);
        for p in &c.props {
            let pair = if p.name == "class" {
                Some("style".to_owned())
            } else if p.name == "style" {
                Some("class".to_owned())
            } else if let Some(part) = p.name.strip_suffix("Class") {
                Some(format!("{part}Style"))
            } else {
                p.name
                    .strip_suffix("Style")
                    .map(|part| format!("{part}Class"))
            };
            if let Some(pair) = pair
                && !has(&pair)
            {
                wrong.push(format!("{}.{} without `{pair}`", c.export, p.name));
            }
        }
    }
    assert!(wrong.is_empty(), "unpaired parts:\n{}", wrong.join("\n"));
}

/// T1–T4: props every component names alike have one type.
#[test]
fn shared_props_have_one_type() {
    let mut wrong = Vec::new();
    for c in specs() {
        let ts = |name: &str| {
            c.props
                .iter()
                .find(|p| p.name == name)
                .map(|p| p.ts.as_str())
        };
        if let Some(t) = ts("size")
            && t != "Size"
            && t != "Size | null"
        {
            wrong.push(format!("{}.size: {t}", c.export));
        }
        if let Some(t) = ts("variant")
            && !t.ends_with("Variant")
        {
            wrong.push(format!("{}.variant: {t}", c.export));
        }
        if let Some(t) = ts("role")
            && t != "AccessibilityRole | null"
        {
            wrong.push(format!("{}.role: {t}", c.export));
        }
        if let Some(t) = ts("hitSlop")
            && !t.starts_with("number | Partial<Edges>")
        {
            wrong.push(format!("{}.hitSlop: {t}", c.export));
        }
        for p in c
            .props
            .iter()
            .filter(|p| p.name.ends_with("Placement") || p.name == "placement")
        {
            if !p.ts.contains("Placement") {
                wrong.push(format!("{}.{}: {}", c.export, p.name, p.ts));
            }
        }
        // A host prop the component declares itself keeps its type.
        for p in c.props.iter().filter(|p| HOST_PROPS.contains(&p.name)) {
            let expected = match p.name {
                "accessibilityLabel" | "accessibilityHint" | "accessibilityDescription" => {
                    Some("string | null")
                }
                "class" => Some("string | null"),
                "style" => Some("StyleProp<ViewStyle>"),
                _ => None,
            };
            if let Some(expected) = expected
                && p.ts != expected
            {
                wrong.push(format!("{}.{}: {} (`{expected}`)", c.export, p.name, p.ts));
            }
        }
        if ts("iconOnly").is_some() && ts("accessibilityLabel").is_none() {
            wrong.push(format!(
                "{}: `iconOnly` without `accessibilityLabel`",
                c.export
            ));
        }
    }
    assert!(wrong.is_empty(), "types:\n{}", wrong.join("\n"));
}

/// N5: the library's own string unions are camel case words.
#[test]
fn enum_values_are_camel_case() {
    let ours = nsh_core::element::declarations(&nsh_longbridge::registry(), &[]);
    let base = nsh_core::element::declarations(&nsh_base::registry(), &[]);
    let mut wrong = Vec::new();
    for line in ours.lines() {
        let Some(rest) = line.strip_prefix("export type ") else {
            continue;
        };
        let Some((name, values)) = rest.split_once(" = ") else {
            continue;
        };
        if base.contains(&format!("export type {name} ="))
            || NSH_TYPES.contains(&name)
            || KEBAB_VALUES.iter().any(|(n, _)| *n == name)
        {
            continue;
        }
        for value in values.trim_end_matches(';').split(" | ") {
            if let Some(word) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"'))
                && !camel(word)
            {
                wrong.push(format!("{name}: \"{word}\""));
            }
        }
    }
    assert!(wrong.is_empty(), "values:\n{}", wrong.join("\n"));
}

/// R1–R3: the Rust face of each component is exported at the crate root:
/// its type, its element, its builder function, its event enum (or the one
/// it shares) and its ref's API.
#[test]
fn rust_exports_follow_the_components() {
    let lib = read("src/lib.rs");
    let exported = |name: &str| {
        lib.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|w| w == name)
    };
    let specs = specs();
    let mut missing = Vec::new();
    for c in &specs {
        let snake = words(&c.export).join("_");
        let mut wanted = vec![c.export.clone(), format!("{}Element", c.export), snake];
        if !c.methods.is_empty() {
            wanted.push(format!("{}Api", c.export));
        }
        for name in wanted {
            if !exported(&name) {
                missing.push(name);
            }
        }
        if !c.events.is_empty() && !exported(&format!("{}Event", c.export)) {
            let names = |s: &ComponentSpec| s.events.iter().map(|e| e.name).collect::<Vec<_>>();
            let shared = specs.iter().any(|o| {
                o.export != c.export
                    && names(o) == names(c)
                    && exported(&format!("{}Event", o.export))
            });
            if !shared {
                missing.push(format!("{}Event", c.export));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "not exported from src/lib.rs: {missing:?}"
    );
}

/// K1: component tokens are kebab-case, documented, and start with their
/// component's name, its module's (`toast` for `Toaster`) or their
/// family's (`input`, `popover`, `menu`, `scrollbar`).
#[test]
fn tokens_are_named_for_their_component() {
    let mut owners: Vec<String> = Vec::new();
    for c in specs() {
        owners.push(words(&c.export).join("-"));
        if let Some(module) = c.name.rsplit("::").nth(1) {
            owners.push(module.replace('_', "-"));
        }
    }
    owners.extend(["input", "popover", "menu", "scrollbar"].map(String::from));
    let tiers: Vec<&str> = nsh_longbridge::theme::seeds::TOKENS
        .iter()
        .chain(nsh_longbridge::theme::semantic::TOKENS)
        .map(|t| t.name)
        .collect();
    let mut wrong = Vec::new();
    for t in nsh_longbridge::theme::registry() {
        // A text tier's line height is Tailwind 4's `--text-*--line-height`:
        // the tier's name, `--line-height`.
        let name = match t.name.strip_suffix("--line-height") {
            Some(tier) if tier.starts_with("text-") && tiers.contains(&tier) => tier,
            _ => t.name,
        };
        let kebab = name.split('-').all(|w| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
        if !kebab {
            wrong.push(format!("{}: not kebab-case", t.name));
        }
        if t.doc.trim().is_empty() {
            wrong.push(format!("{}: no doc comment", t.name));
        }
        if tiers.contains(&t.name) {
            continue;
        }
        let owned = owners
            .iter()
            .any(|o| t.name == o || t.name.starts_with(&format!("{o}-")));
        if !owned {
            wrong.push(format!("{}: no component of that name", t.name));
        }
    }
    assert!(wrong.is_empty(), "tokens:\n{}", wrong.join("\n"));
}

/// The exceptions are still needed: one that no longer applies is removed.
#[test]
fn every_exception_is_used() {
    let specs = specs();
    let find = |c: &str| specs.iter().find(|s| s.export == c);
    for (c, name, _) in NAMES.iter().chain(CONTROLLED) {
        let spec = find(c).unwrap_or_else(|| panic!("exception for a missing component {c}"));
        assert!(
            spec.props.iter().any(|p| p.name == *name),
            "exception {c}.{name} no longer applies: remove it"
        );
    }
    for c in WITHOUT_SPEC {
        assert!(
            !index().contains_key(*c),
            "{c} has a spec now: remove it from WITHOUT_SPEC"
        );
    }
}

/// The helpers read what the rules mean.
#[test]
fn the_helpers_read_names() {
    assert_eq!(words("AlertDialogAction"), ["alert", "dialog", "action"]);
    assert_eq!(
        fields("{ open: boolean; reason: OpenChangeReason }"),
        ["open", "reason"]
    );
    assert_eq!(fields("{ value: (string)[] }"), ["value"]);
    assert!(fields("void").is_empty());
    assert_eq!(handler("openChange"), "onOpenChange");
    assert!(camel("closeOnEscape") && !camel("CloseOnEscape") && !camel("close-on"));
}

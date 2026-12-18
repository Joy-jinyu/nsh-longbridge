//! `HostConventions` and `HostConvention`: what a host sets, by name, in
//! the theme it gives its apps (`docs/tokens.md`, "Host conventions").

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use nsh_longbridge::{
    AccordionTriggerIconSide, DatePickerIconSide, DialogFooterLayout, DialogFooterOrder,
    DialogHeaderAlign, HostConvention, HostConventions, ListPresentation, MenuItemCheckSide,
    MenuItemIconSide, MenuPresentation, NumberInputControls, RadioGroupItemIndicator, SelectCover,
    SelectTriggerIcon, TabsListOverflow, ToastCloseButton, ToastPlacement,
    theme::{
        HostConventionDecl, HostKind, default_theme_json, registry, switch_from_token_value,
        switch_to_token_value,
    },
};

/// Every number token of `themes/default.json` (its `theme` section) with
/// its value.
fn default_numbers() -> BTreeMap<String, String> {
    let json: serde_json::Value = serde_json::from_str(&default_theme_json()).unwrap();
    json["cssVars"]["theme"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect()
}

#[test]
fn a_builder_gives_only_what_is_set() {
    assert!(HostConventions::default().to_tokens().is_empty());
    let web = HostConventions::default()
        .link_cursor(false)
        .menu_shortcut_visible(false)
        .accordion_trigger_hover_underline(true);
    let mut set = HostConventions::default();
    set.link_cursor = Some(false);
    assert_eq!(set.to_tokens(), [("link-cursor", "0")]);
    assert_eq!(
        web.to_tokens(),
        [
            ("menu-shortcut-visible", "0"),
            ("link-cursor", "0"),
            ("accordion-trigger-hover-underline", "1"),
        ]
    );
}

#[test]
fn the_defaults_are_the_default_themes() {
    let numbers = default_numbers();
    let defaults = HostConventions::defaults().to_tokens();
    assert!(!defaults.is_empty());
    for (name, value) in defaults {
        let theme = numbers
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not in themes/default.json"));
        assert_eq!(theme, value, "{name}");
    }
}

#[test]
fn a_switch_goes_to_its_value_and_back() {
    for on in [true, false] {
        assert_eq!(switch_from_token_value(switch_to_token_value(on)), Some(on));
    }
    assert_eq!(switch_from_token_value("1.0"), Some(true));
    assert_eq!(switch_from_token_value(" 0 "), Some(false));
    assert_eq!(switch_from_token_value("on"), None);
}

// The generated files: `docs/host-conventions.json`, the manifest, and the
// tables of `docs/tokens.md` "Host conventions", made from
// `HostConventions::decls()`.
// `NSH_LONGBRIDGE_WRITE=1 cargo test --test host_conventions` rewrites them.

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn writing() -> bool {
    std::env::var_os("NSH_LONGBRIDGE_WRITE").is_some()
}

const OUT_OF_DATE: &str = "run `NSH_LONGBRIDGE_WRITE=1 cargo test --test host_conventions`";

/// `path` holds `content`, or is rewritten to when writing.
fn check_file(path: &Path, content: &str) {
    if writing() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
        return;
    }
    let text = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        text == content,
        "{} is out of date: {OUT_OF_DATE}",
        path.display()
    );
}

/// A token's doc comment, on one line.
fn token_doc(name: &str) -> String {
    let decl = registry()
        .into_iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("{name} is not a token"));
    decl.doc.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn kind(d: &HostConventionDecl) -> &'static str {
    match d.kind {
        HostKind::Switch => "switch",
        HostKind::Choice => "choice",
    }
}

fn q(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

fn manifest() -> String {
    let decls = HostConventions::decls();
    let mut out =
        String::from("{\n  \"name\": \"nsh-longbridge host conventions\",\n  \"tokens\": [\n");
    for (i, d) in decls.iter().enumerate() {
        out += "    {\n";
        out += &format!("      \"name\": {},\n", q(d.token));
        out += &format!("      \"kind\": \"{}\",\n", kind(d));
        if let Some(e) = d.enum_name {
            out += &format!("      \"enum\": {},\n", q(e));
        }
        out += &format!("      \"doc\": {},\n", q(&token_doc(d.token)));
        out += "      \"values\": [\n";
        for (j, v) in d.values.iter().enumerate() {
            let comma = if j + 1 < d.values.len() { "," } else { "" };
            out += &format!(
                "        {{ \"value\": {}, \"name\": {}, \"doc\": {} }}{comma}\n",
                v.value,
                q(v.name),
                q(v.doc)
            );
        }
        out += "      ],\n";
        out += &format!("      \"default\": {},\n", d.default);
        let by: Vec<String> = d.read_by.iter().map(|c| q(c)).collect();
        out += &format!("      \"read_by\": [{}]\n", by.join(", "));
        out += if i + 1 < decls.len() {
            "    },\n"
        } else {
            "    }\n"
        };
    }
    out + "  ]\n}\n"
}

/// The generated block between `<!-- host-conventions -->` and
/// `<!-- /host-conventions -->` in `path`.
fn check_block(path: &Path, content: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let open = "<!-- host-conventions -->\n";
    let close = "<!-- /host-conventions -->";
    let start = text.find(open).expect("no <!-- host-conventions -->") + open.len();
    let end = start
        + text[start..]
            .find(close)
            .expect("no <!-- /host-conventions -->");
    if writing() {
        std::fs::write(path, format!("{}{content}{}", &text[..start], &text[end..])).unwrap();
        return;
    }
    assert!(
        text[start..end] == *content,
        "the host conventions in {} are out of date: {OUT_OF_DATE}",
        path.display()
    );
}

fn markdown() -> String {
    let decls = HostConventions::decls();
    let by = |d: &HostConventionDecl| {
        d.read_by
            .iter()
            .map(|c| format!("`{c}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = String::from(
        "| Switch | Default | 0 (`Off`) | 1 (`On`) | Read by |\n|---|---|---|---|---|\n",
    );
    for d in decls.iter().filter(|d| d.kind == HostKind::Switch) {
        out += &format!(
            "| `{}` | {} | {} | {} | {} |\n",
            d.token,
            d.default,
            d.values[0].doc,
            d.values[1].doc,
            by(d)
        );
    }
    for d in decls.iter().filter(|d| d.kind == HostKind::Choice) {
        out += &format!(
            "\n#### `{}`\n\nRust `{}`; read by {}.\n\n| Value | Name | Draws | Default |\n|---|---|---|---|\n",
            d.token,
            d.enum_name.unwrap(),
            by(d)
        );
        for v in d.values {
            let mark = if v.value == d.default { "✓" } else { "" };
            out += &format!("| {} | `{}` | {} | {mark} |\n", v.value, v.name, v.doc);
        }
    }
    out
}

#[test]
fn the_generated_files_follow_the_code() {
    check_file(&root().join("docs/host-conventions.json"), &manifest());
    check_block(&root().join("docs/tokens.md"), &markdown());
}

#[test]
fn every_convention_is_a_number_token_with_its_values_in_order() {
    let numbers = default_numbers();
    for d in HostConventions::decls() {
        assert!(
            numbers.contains_key(d.token),
            "{} is not a number token",
            d.token
        );
        for (i, v) in d.values.iter().enumerate() {
            assert_eq!(v.value as usize, i, "{}: {}", d.token, v.name);
            assert!(
                v.name.chars().next().is_some_and(char::is_uppercase)
                    && v.name.chars().all(char::is_alphanumeric),
                "{}: {} is not UpperCamelCase",
                d.token,
                v.name
            );
        }
        assert!(
            d.values.iter().any(|v| v.value == d.default),
            "{}: no value {}",
            d.token,
            d.default
        );
        assert!(!d.read_by.is_empty(), "{} is read by nothing", d.token);
    }
}

/// Each of `T`'s values goes to its number and back, and the number is
/// the value's place in `VALUES`.
fn round_trip<T: HostConvention + PartialEq + std::fmt::Debug>() {
    assert!(T::VALUES.len() > 1, "{}", T::TOKEN);
    for (i, v) in T::VALUES.iter().enumerate() {
        let parsed = T::from_token_value(&v.value.to_string())
            .unwrap_or_else(|| panic!("{}: {}", T::TOKEN, v.value));
        assert_eq!(parsed.to_token_value(), v.value.to_string(), "{}", T::TOKEN);
        assert_eq!(v.value as usize, i, "{}", T::TOKEN);
        assert_eq!(T::from_token_value(&format!("{}.0", v.value)), Some(parsed));
    }
    assert_eq!(T::from_token_value(&T::VALUES.len().to_string()), None);
    assert_eq!(T::from_token_value("x"), None);
}

#[test]
fn every_choice_goes_to_its_number_and_back() {
    round_trip::<DialogHeaderAlign>();
    round_trip::<DialogFooterLayout>();
    round_trip::<DialogFooterOrder>();
    round_trip::<ToastPlacement>();
    round_trip::<ToastCloseButton>();
    round_trip::<MenuItemIconSide>();
    round_trip::<MenuItemCheckSide>();
    round_trip::<MenuPresentation>();
    round_trip::<ListPresentation>();
    round_trip::<SelectCover>();
    round_trip::<SelectTriggerIcon>();
    round_trip::<DatePickerIconSide>();
    round_trip::<NumberInputControls>();
    round_trip::<AccordionTriggerIconSide>();
    round_trip::<TabsListOverflow>();
    round_trip::<RadioGroupItemIndicator>();
}

/// The theme studio's panel (`gallery/theme.ts` `hostTokens`) has every
/// convention, with a label per value.
#[test]
fn the_gallerys_panel_lists_every_convention() {
    let text = std::fs::read_to_string(root().join("gallery/theme.ts")).unwrap();
    let start = text.find("export const hostTokens").expect("no hostTokens");
    let end = start + text[start..].find("];").unwrap();
    let panel: Vec<(String, usize)> = text[start..end]
        .lines()
        .filter_map(|l| {
            let name = l.split("name: \"").nth(1)?.split('"').next()?;
            let values = l.split("values: [").nth(1)?.split(']').next()?;
            Some((
                name.to_owned(),
                values.split(',').filter(|v| !v.trim().is_empty()).count(),
            ))
        })
        .collect();
    let mut decls: Vec<(String, usize)> = HostConventions::decls()
        .iter()
        .map(|d| (d.token.to_owned(), d.values.len()))
        .collect();
    let mut panel_sorted = panel.clone();
    panel_sorted.sort();
    decls.sort();
    assert_eq!(panel_sorted, decls);
}

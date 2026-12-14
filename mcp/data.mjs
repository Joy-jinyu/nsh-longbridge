// What the server knows about the library, read from the files the
// repository generates and checks: the component index and references
// (`cargo test --test skill`), the specs' API tables (`cargo test --test
// api` keeps them in step with the code), `docs/tokens.md` and
// `themes/*.json` (`cargo test --test tokens`). Nothing here is a copy.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
export const SKILL = join(ROOT, "skills/nsh-longbridge");
export const REFERENCES = join(SKILL, "references");
export const SPECS = join(ROOT, "docs/components");
export const THEMES = join(ROOT, "themes");
export const REPOSITORY = "https://github.com/longbridge/nsh-longbridge";

// Only errors deliberately written for the caller go into tool results.
export class ToolError extends Error {}

export const isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
export const read = (path) => readFileSync(path, "utf8").replace(/\r\n/g, "\n");
export const lower = (s) => String(s).toLowerCase();
export const kebab = (s) => String(s).replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
export const snake = (s) => kebab(s).replace(/-/g, "_");
export const pascal = (s) =>
  String(s)
    .split(/[-_\s]+/)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join("");

/** Memoizes a loader: the files do not change while the server runs. */
const once = (f) => {
  let value;
  let done = false;
  return () => {
    if (!done) {
      value = f();
      done = true;
    }
    return value;
  };
};

// ---- The component index ----

/** Each row of the component index: its key (file name), its names, what
 * it is for and what it is not for. */
export const components = once(() => {
  const rows = [];
  for (const line of read(join(REFERENCES, "components.md")).split("\n")) {
    const link = line.match(/^\| \[`(\w+)`\]\(([\w-]+)\.md\)(.*?) \| (.*) \| (.*) \|$/);
    if (!link) continue;
    const [, name, key, rest, forText, notFor] = link;
    const parts = [...rest.matchAll(/`(\w+)(?:\(\))?`/g)].map((m) => m[1]);
    rows.push({ key, name, parts, for: forText, notFor });
  }
  return rows;
});

/** Prefixes are hints for check_usage, never a successful lookup. */
export function componentFamily(name) {
  const n = lower(name);
  return components()
    .filter((c) => n.startsWith(lower(c.name)))
    .sort((a, b) => b.name.length - a.name.length)[0];
}

/** The index lists components and functions. A type such as SelectItem
 * must occur in the family's API types, not just a migration example. */
export function findComponent(name) {
  const n = lower(name).replace(/\s+/g, "").replace(/\(\)$/, "");
  const indexed = components().find(
    (c) => c.key === n || lower(c.name) === n || c.parts.some((p) => lower(p) === n),
  );
  if (indexed) return indexed;
  const family = componentFamily(n);
  if (!family) return;
  const api = section(read(join(SPECS, `${family.key}.md`)), "API") ?? "";
  for (const { head, rows } of tables(api)) {
    const col = head.indexOf("type");
    if (col >= 0 && rows.some((row) => lower(row[col] ?? "").split(/\W+/).includes(n))) return family;
  }
}

/** A Markdown file without its generated-file comment. */
export const markdown = (path) => read(path).replace(/^<!--[^\n]*-->\n+/, "");

/** The section of `text` under `## heading`, up to the next `## `. */
export function section(text, heading) {
  const start = text.indexOf(`\n## ${heading}\n`);
  if (start < 0) return null;
  const end = text.indexOf("\n## ", start + 4);
  return text.slice(start + 1, end < 0 ? undefined : end).trim();
}

/** A component's tokens: the generated table in its spec. */
export function tokenTable(key) {
  const spec = join(SPECS, `${key}.md`);
  if (!existsSync(spec)) return null;
  const text = read(spec);
  const m = text.match(/<!-- tokens:[\w-]+ -->\n([\s\S]*?)<!-- \/tokens -->/);
  return m ? m[1].trim() : section(text, "Tokens");
}

export const presets = () =>
  readdirSync(THEMES)
    .filter((f) => f.endsWith(".json"))
    .map((f) => f.slice(0, -5));

// ---- The API, from the specs' tables ----

/** The cells of a Markdown table row, `\|` kept inside a cell. */
function cells(line) {
  const out = [];
  let cell = "";
  let code = false;
  for (let i = 1; i < line.length; i++) {
    const ch = line[i];
    if (ch === "\\" && line[i + 1] === "|") {
      cell += "|";
      i++;
    } else if (ch === "`") {
      code = !code;
      cell += ch;
    } else if (ch === "|" && !code) {
      out.push(cell.trim());
      cell = "";
    } else cell += ch;
  }
  return out;
}

const SEPARATOR = /^\|[\s|:-]+\|$/;

/** The tables of `text`: each a header and rows of cells. Rows with no
 * header of their own (a table broken by a paragraph) continue the table
 * before them. */
function tables(text) {
  const out = [];
  let table = null;
  let fence = false;
  const lines = text.split("\n");
  lines.forEach((line, n) => {
    if (line.startsWith("```")) fence = !fence;
    if (!fence && line.startsWith("|")) {
      if (SEPARATOR.test(line)) return;
      if (!table && SEPARATOR.test(lines[n + 1] ?? "")) out.push((table = { head: cells(line).map(lower), rows: [] }));
      else if (!table && out.length) (table = out[out.length - 1]).rows.push(cells(line));
      else table?.rows.push(cells(line));
    } else table = null;
  });
  return out;
}

/** The paragraphs and list items of `text` outside tables and code. */
function prose(text) {
  const out = [];
  let current = "";
  let fence = false;
  const flush = () => {
    if (current.trim()) out.push(current.trim());
    current = "";
  };
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) {
      fence = !fence;
      flush();
      continue;
    }
    if (fence || line.startsWith("|") || line.startsWith("#") || !line.trim()) {
      flush();
      continue;
    }
    if (/^\s*(-|\d+\.) /.test(line)) flush();
    current += ` ${line}`;
  }
  flush();
  return out;
}

/** A paragraph naming what a component does not take (`Left out: …`,
 * `Not exposed, though nsh/base has them: …`) or another library's names
 * (`Coming from a part-based API: …`). */
const NOT_TAKEN = /^(-\s+)?(\*\*)?(Left out|Not exposed|Not taken|Not offered|Not yet|Coming from|No |Unlike|Omitted|Dropped|Never|Instead of)/;

const spans = (cell) => [...cell.matchAll(/`([^`]+)`/g)].map((m) => m[1]);

/** The camel-case name a span starts with: `onChange({ value })` →
 * `onChange`; none for `<Card>` or a value. */
const camelName = (span) => span.match(/^([a-z][A-Za-z0-9]*)(?:$|[(?=\s])/)?.[1];
/** The snake-case name of a Rust span: `default_open`, `.child(..)`,
 * `card()`; none for a path (`ButtonEvent::Press`). */
const rustName = (span) =>
  span.includes("::") ? undefined : span.match(/^\.?([a-z][a-z0-9_]*)(?:$|\()/)?.[1];

/** The top-level ` / `-separated chunks of a type cell, outside code. */
function chunks(cell) {
  const out = [""];
  let code = false;
  for (let i = 0; i < cell.length; i++) {
    if (cell[i] === "`") code = !code;
    if (!code && cell.startsWith(" / ", i)) {
      out.push("");
      i += 2;
    } else out[out.length - 1] += cell[i];
  }
  return out;
}

/** What a type cell allows: its string values when the TSX type is only
 * literals (`"default" | "unstyled"`), the type's name, and the Rust enum
 * named with it. */
function typeOf(cell) {
  const [ts, rust = ""] = chunks(cell);
  const literal = /^(\s*"[^"]*"\s*\|?|\s*null\s*\|?|\s*undefined\s*\|?)+$/;
  const tsSpans = spans(ts.replace(/\([^)]*\)\s*$/, ""));
  const values = [];
  let closed = tsSpans.length > 0;
  for (const s of tsSpans) {
    if (literal.test(s)) values.push(...[...s.matchAll(/"([^"]*)"/g)].map((m) => m[1]));
    else closed = false;
  }
  const named = tsSpans.length === 1 && /^[A-Z]\w*( \| null)?$/.test(tsSpans[0]) ? tsSpans[0].replace(/ \| null$/, "") : null;
  // The Rust enum: the Rust chunk's type, or one in parentheses after the
  // TSX literals (`"vertical" | "horizontal" (FieldOrientation)`).
  const enumName =
    spans(rust).find((s) => /^[A-Z]\w*$/.test(s)) ??
    ts.match(/\(`([A-Z]\w*)`\)\s*$/)?.[1] ??
    named;
  return { values: closed && values.length ? values : null, named, enumName };
}

/** Makes an empty API record. */
const api = () => ({
  props: new Set(),
  rust: new Set(),
  builders: new Set(),
  // prop → its values, `null` when one of its rows does not list them.
  values: new Map(),
  // prop → the type its rows name (`Size`), to resolve later; `?` when
  // they disagree or name none.
  named: new Map(),
  inherits: new Set(),
  // Another library's prop → this library's (`onValueChange` → `onChange`).
  aliases: new Map(),
  // Another library's part (`SelectTrigger`) → the sentence saying what it
  // is here.
  partNotes: new Map(),
});

/** The API one spec documents: from its "API" section's tables. */
function specApi(body) {
  const out = api();
  for (const { head, rows } of tables(body)) {
    const tsCols = head.flatMap((h, i) =>
      ["tsx", "event", "props", "takes", "customize with", "styled by", "class / style", "in classes"].includes(
        h.replace(/`/g, ""),
      )
        ? [i]
        : [],
    );
    const rustCols = head.flatMap((h, i) => (h.startsWith("rust") ? [i] : []));
    const typeCol = head.indexOf("type");
    if (!tsCols.length && !rustCols.length) continue;
    for (const row of rows) {
      const names = [];
      for (const i of tsCols) {
        for (const s of spans(row[i] ?? "")) {
          // `class` / `<part>Class` are patterns, not names.
          if (s.includes("<")) continue;
          const name = camelName(s);
          if (name) names.push(name);
        }
      }
      for (const name of names) out.props.add(name);
      for (const i of rustCols) {
        for (const s of spans(row[i] ?? "")) {
          const name = rustName(s);
          if (!name) continue;
          if (s.endsWith("()")) out.builders.add(name);
          else out.rust.add(name);
          // A builder chained in the cell (`toast(title)…show()`).
          for (const m of s.matchAll(/\.([a-z][a-z0-9_]*)\(/g)) out.rust.add(m[1]);
        }
      }
      if (typeCol >= 0 && head[0].replace(/`/g, "") !== "option") {
        const t = typeOf(row[typeCol] ?? "");
        for (const name of names) {
          const before = out.values.get(name);
          if (!t.values || before === null) out.values.set(name, null);
          else out.values.set(name, [...new Set([...(before ?? []), ...t.values])]);
          // Rows of one name on different components of the spec may
          // differ (`InputGroup`'s `variant`, `InputGroupButton`'s): a
          // named type is used only when every row names it.
          const sig = t.named ?? (t.values ? t.values.join("|") : "?");
          if (!out.named.has(name)) out.named.set(name, sig);
          else if (out.named.get(name) !== sig) out.named.set(name, "?");
        }
        if (t.enumName && t.values) out.enums = { ...(out.enums ?? {}), [t.enumName]: t.values };
      }
    }
  }
  // Props and events the prose names: "These are Input's props: `value`,
  // …", "Event: `onSelect` (`.on_select(..)`)". A name the prose gives as
  // left out is not taken.
  for (const p of prose(body)) {
    // "Coming from a part-based API: … `onValueChange` is `onChange`":
    // what another library's names are here, for suggestions.
    if (/^Coming from/.test(p)) {
      for (const m of p.matchAll(/`(\w+)` (?:is|are) `(\w+)`/g)) out.aliases.set(m[1], m[2]);
      for (const sentence of p.split(/(?<=[.;])\s+/)) {
        for (const m of sentence.matchAll(/`<(\w+)/g)) if (!out.partNotes.has(m[1])) out.partNotes.set(m[1], sentence.trim());
      }
    }
    if (NOT_TAKEN.test(p)) continue;
    for (const m of p.matchAll(/`([^`]+)`/g)) {
      const s = m[1];
      // "`onChange` is NSH's name, not `onValueChange`".
      if (s.includes("<") || /\b(not|never|no|nor|without|instead of|rather than)\s+$/i.test(p.slice(0, m.index))) continue;
      const name = camelName(s);
      // Examples and payload fields such as clickCount are not props.
      if (name && (/^on[A-Z]/.test(name) || /\bprops?\b/.test(p))) out.props.add(name);
      for (const m of s.matchAll(/(?:^|\.)([a-z][a-z0-9_]*_[a-z0-9_]+|on_\w+)\(/g)) out.rust.add(m[1]);
    }
  }
  for (const p of [...out.props]) if (/^on[A-Z]/.test(p)) out.rust.add(snake(p));
  // "`DialogClose` takes `Button`'s props", "`Label`'s props", "[Input's
  // props](input.md#props)".
  for (const m of body.matchAll(/`([A-Z]\w+)`'s (?:props|events)|\[([A-Z]\w+)'s (?:props|events)\]/g)) {
    out.inherits.add(m[1] ?? m[2]);
  }
  return out;
}

/** `foundation`'s `Size`, as `docs/conventions.md` lists its values. */
function sizeValues() {
  const m = read(join(ROOT, "docs/conventions.md")).match(/`Size` \(([^;)]*)/);
  return m ? spans(m[1]) : null;
}

/** `ThemeScope`'s props, from `docs/tokens.md` "Scopes": its bullets. */
function themeScopeApi() {
  const out = api();
  const body = section(read(join(ROOT, "docs/tokens.md")), "Scopes") ?? "";
  for (const m of body.matchAll(/^- `(\w+)`:(.*)$/gm)) {
    out.props.add(m[1]);
    out.rust.add(snake(m[1]));
    const values = [...m[2].matchAll(/`"(\w+)"`/g)].map((v) => v[1]);
    out.values.set(m[1], values.length ? values : null);
  }
  out.props.add("children");
  out.builders.add("theme_scope");
  return out;
}

/** Every component's API (by export name), what each export is, the named
 * types' values and the Rust enums' values. */
export const library = once(() => {
  const bySpec = new Map();
  const exports = new Map(); // name → { key, kind, api }
  for (const c of components()) {
    const path = join(SPECS, `${c.key}.md`);
    if (!existsSync(path)) continue;
    const body = section(read(path), "API") ?? "";
    const shared = specApi(body);
    bySpec.set(c.key, shared);
    // A family can document each export under its own heading. Keep
    // those props local (e.g. TabsList.variant is not a TabsTrigger prop).
    // Other specs share tables, so keep their combined API.
    const names = [c.name, ...c.parts];
    const parts = new Map();
    for (const block of body.split(/^### /m)) {
      const name = block.startsWith("Events\n") ? c.name : block.match(/^`(\w+)`(?: props| events)?\n/)?.[1];
      if (name) parts.set(name, (parts.get(name) ?? "") + block);
    }
    const separate = names.length > 1 && names.every((name) => parts.has(name));
    for (const name of names) {
      const kind = /^[a-z]/.test(name) ? "function" : "component";
      exports.set(name, { key: c.key, kind, api: separate ? specApi(parts.get(name)) : shared });
    }
  }
  bySpec.set("theme-scope", themeScopeApi());
  exports.set("ThemeScope", { key: "theme-scope", kind: "component", api: bySpec.get("theme-scope") });
  const apis = new Set([...bySpec.values(), ...[...exports.values()].map((e) => e.api)]);

  // A spec whose components take another's props (`DialogClose` takes
  // `Button`'s) gets that spec's names too.
  for (let changed = true; changed; ) {
    changed = false;
    for (const own of apis) {
      for (const name of own.inherits) {
        const other = exports.get(name)?.api;
        if (!other || other === own) continue;
        for (const field of ["props", "rust"]) {
          for (const n of other[field]) {
            if (!own[field].has(n)) {
              own[field].add(n);
              changed = true;
            }
          }
        }
        // A name both have with other values is left unjudged.
        for (const [n, v] of other.values) {
          if (!own.values.has(n)) own.values.set(n, v);
          else if (JSON.stringify(own.values.get(n)) !== JSON.stringify(v)) own.values.set(n, null);
        }
        for (const [n, v] of other.named) {
          if (!own.named.has(n)) own.named.set(n, v);
          else if (own.named.get(n) !== v) own.named.set(n, "?");
        }
      }
    }
  }

  const types = new Map();
  const size = sizeValues();
  if (size) types.set("Size", size);
  for (const a of apis) for (const [n, v] of Object.entries(a.enums ?? {})) types.set(n, v);
  // A prop typed only by a named type the tables resolve elsewhere
  // (`InputVariant`, `Size`) takes its values.
  for (const a of apis) {
    for (const [prop, name] of a.named) {
      if (a.values.get(prop) === null && types.has(name)) a.values.set(prop, types.get(name));
    }
  }
  return { bySpec, exports, types };
});

/** The API of an export, or `undefined` for one the specs do not document. */
export function apiOf(name) {
  return library().exports.get(name)?.api;
}

// ---- Tokens ----

/** Every token: its kind (`color`, `length`, `number`, `font`), from
 * `themes/default.json` (every token the library declares, generated from
 * its registry) and the seeds of `docs/tokens.md` NSH itself provides. */
export const tokens = once(() => {
  const vars = JSON.parse(read(join(THEMES, "default.json"))).cssVars;
  const out = new Map();
  for (const name of Object.keys(vars.light ?? {})) out.set(name, "color");
  for (const name of Object.keys(vars.dark ?? {})) out.set(name, "color");
  const theme = vars.theme ?? {};
  const kindOf = (name, seen = new Set()) => {
    const value = String(theme[name] ?? "");
    if (/\d(px|rem)\b/.test(value)) return "length";
    const ref = value.match(/var\(--([\w-]+)\)/);
    if (ref && !seen.has(ref[1]) && ref[1] in theme) return kindOf(ref[1], seen.add(name));
    return "number";
  };
  for (const name of Object.keys(theme)) out.set(name, kindOf(name));
  // The seed table's fonts (`font-sans` / `font-mono`): NSH's, so not in
  // the library's default file.
  const seeds = section(read(join(ROOT, "docs/tokens.md")), "Three tiers") ?? "";
  for (const m of seeds.matchAll(/`(font-[a-z]+)`/g)) {
    if (!out.has(m[1]) && !/^font-weight/.test(m[1])) out.set(m[1], "font");
  }
  return out;
});

/** The seed tier: the first table of `docs/tokens.md` "Three tiers". */
export const seeds = once(() => {
  const body = section(read(join(ROOT, "docs/tokens.md")), "Three tiers") ?? "";
  const [first] = tables(body);
  return first ? first.rows.flatMap((r) => spans(r[0])).filter((n) => tokens().has(n)) : [];
});

/** Whether `name` is a token: the library's, or a length's touch value
 * (`<name>-touch`, `docs/tokens.md` "Resolution"). */
export function tokenKind(name) {
  const all = tokens();
  if (all.has(name)) return all.get(name);
  const base = name.endsWith("-touch") ? name.slice(0, -6) : null;
  if (base && all.get(base) === "length") return "length";
  return undefined;
}

// ---- Suggestions ----

function distance(a, b) {
  const row = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    let prev = row[0];
    row[0] = i;
    for (let j = 1; j <= b.length; j++) {
      const next = row[j];
      row[j] = Math.min(row[j] + 1, row[j - 1] + 1, prev + (a[i - 1] === b[j - 1] ? 0 : 1));
      prev = next;
    }
  }
  return row[b.length];
}

/** The candidate closest to `name` (case-insensitive edit distance, a
 * containment breaking ties), or `undefined` when none is within `most`
 * edits. */
export function closest(name, candidates, most = Math.max(2, Math.floor(String(name).length / 3))) {
  const n = lower(name);
  let best;
  let bestScore = Infinity;
  for (const c of candidates) {
    const l = lower(c);
    let score = distance(n, l);
    if (l.includes(n) || n.includes(l)) score -= 0.5;
    if (score < bestScore) {
      best = c;
      bestScore = score;
    }
  }
  return bestScore <= most ? best : undefined;
}

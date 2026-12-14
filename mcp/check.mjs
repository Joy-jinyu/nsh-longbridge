// `check_usage`: reads TSX, Rust or a theme file using the library and
// reports every name the specs do not define, with the closest one that
// they do. It parses simply (JSX tags and attributes, builder chains,
// token names in strings) and lists what it cannot judge rather than
// guessing.

import { apiOf, closest, findComponent, library, pascal, snake, tokenKind, tokens } from "./data.mjs";
import { appTokens, checkTheme, unknownToken } from "./theme.mjs";

/** Props every element takes: NSH's host props (`nsh_core`'s
 * `HOST_PROPS`, which `tests/mcp.rs` checks this list against) and JSX's
 * own. */
export const HOST_PROPS = [
  "class", "classList", "style", "activeStyle", "hoverStyle", "focusStyle", "focusWithinStyle",
  "focusVisibleStyle", "disabledStyle", "testID", "accessible", "accessibilityLabel", "accessibilityHint",
  "accessibilityDescription", "role", "accessibilityState", "accessibilityValue", "accessibilityElementsHidden",
  "importantForAccessibility", "accessibilityLiveRegion", "accessibilityActions", "accessibilityLevel",
  "accessibilityActiveDescendant", "accessibilityControls", "accessibilityDescribedBy", "tooltip", "focusable",
  "onLayout", "onFileDragEnter", "onFileDragLeave", "onFileDrop", "onMouseEnter", "onMouseMove", "onMouseLeave",
  "onMouseUp", "onContextMenu", "onAccessibilityAction", "ios", "android", "macos", "windows", "desktop", "web",
];
const JSX_PROPS = ["key", "ref", "children"];

/** Names from React and the web whose NSH counterparts differ. */
const COMMON_ALIASES = { className: "class", onClick: "onPress", onValueChange: "onChange", onCheckedChange: "onChange" };

/** Builder methods every Rust element has besides its props'. */
const RUST_METHODS = ["child", "children", "key", "node_ref", "component_ref", "into", "into_any", "into_element", "clone"];

/** Tailwind utilities whose value can be a color token (`bg-primary`). */
const COLOR_UTILITIES = [
  "bg", "text", "border", "border-t", "border-b", "border-l", "border-r", "border-x", "border-y", "border-s",
  "border-e", "ring", "ring-offset", "outline", "fill", "stroke", "divide", "placeholder", "caret", "accent",
  "decoration", "from", "via", "to", "shadow",
];

// ---- Positions ----

function lineIndex(text) {
  const starts = [0];
  for (let i = 0; i < text.length; i++) if (text[i] === "\n") starts.push(i + 1);
  return (offset) => {
    let lo = 0;
    let hi = starts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (starts[mid] <= offset) lo = mid;
      else hi = mid - 1;
    }
    return lo + 1;
  };
}

// ---- TSX ----

const IDENT_START = /[A-Za-z_$]/;
const IDENT = /[\w$]/;

/** Parses TSX enough to find each JSX element (its tag and attributes),
 * the string literals and the `token("…")` calls. */
function parseTsx(src) {
  const elements = [];
  const strings = []; // { offset, value }
  let i = 0;

  const skipSpace = () => {
    for (;;) {
      while (i < src.length && /\s/.test(src[i])) i++;
      if (src.startsWith("//", i)) {
        const end = src.indexOf("\n", i);
        i = end < 0 ? src.length : end;
      } else if (src.startsWith("/*", i)) {
        const end = src.indexOf("*/", i + 2);
        i = end < 0 ? src.length : end + 2;
      } else return;
    }
  };

  const quoted = (q) => {
    const start = i;
    i++;
    let value = "";
    while (i < src.length && src[i] !== q) {
      if (src[i] === "\\") {
        value += src[i + 1] ?? "";
        i += 2;
      } else value += src[i++];
    }
    i++;
    strings.push({ offset: start, value });
    return value;
  };

  /** The last significant character before `at`: whether a `<` there
   * opens JSX (after an operator or a bracket) or a type argument (after
   * a name). */
  const jsxAllowed = (at) => {
    let j = at - 1;
    while (j >= 0 && /\s/.test(src[j])) j--;
    if (j < 0) return true;
    if ("(,={}[:?!&|;>".includes(src[j])) return true;
    const word = src.slice(0, j + 1).match(/(\w+)$/)?.[1];
    return word === "return" || word === "default" || word === "yield";
  };

  /** JS until `close` (a `}`, `)` or the end), at bracket depth 0. */
  function js(close) {
    let depth = 0;
    while (i < src.length) {
      const ch = src[i];
      if (src.startsWith("//", i) || src.startsWith("/*", i)) skipSpace();
      else if (ch === '"' || ch === "'") quoted(ch);
      else if (ch === "`") template();
      else if (ch === "<" && (src[i + 1] === ">" || IDENT_START.test(src[i + 1] ?? "")) && jsxAllowed(i)) element();
      else if (ch === "{" || ch === "(" || ch === "[") {
        depth++;
        i++;
      } else if (ch === "}" || ch === ")" || ch === "]") {
        if (depth === 0 && ch === close) return;
        depth--;
        i++;
      } else i++;
    }
  }

  function template() {
    const start = i;
    i++;
    let value = "";
    while (i < src.length && src[i] !== "`") {
      if (src[i] === "\\") {
        value += src[i + 1] ?? "";
        i += 2;
      } else if (src.startsWith("${", i)) {
        i += 2;
        js("}");
        i++;
        value += " ";
      } else value += src[i++];
    }
    i++;
    strings.push({ offset: start, value });
  }

  /** A JSX element at `<`, with its children. */
  function element() {
    const start = i;
    i++;
    if (src[i] === ">") {
      i++;
      children("");
      return;
    }
    let tag = "";
    while (i < src.length && /[\w$.:-]/.test(src[i])) tag += src[i++];
    const el = { tag, offset: start, attributes: [], spread: false };
    elements.push(el);
    for (;;) {
      skipSpace();
      if (i >= src.length) return;
      if (src.startsWith("/>", i)) {
        i += 2;
        return;
      }
      if (src[i] === ">") {
        i++;
        children(tag);
        return;
      }
      if (src[i] === "{") {
        // `{...props}`: what it holds is not known here.
        el.spread = true;
        i++;
        js("}");
        i++;
        continue;
      }
      const at = i;
      let name = "";
      while (i < src.length && /[\w$:-]/.test(src[i])) name += src[i++];
      if (!name) {
        i++;
        continue;
      }
      const attr = { name, offset: at, string: null, expression: null };
      skipSpace();
      if (src[i] === "=") {
        i++;
        skipSpace();
        if (src[i] === '"' || src[i] === "'") attr.string = quoted(src[i]);
        else if (src[i] === "{") {
          const from = ++i;
          js("}");
          attr.expression = { from, to: i };
          i++;
        } else if (src[i] === "<") element();
      }
      el.attributes.push(attr);
    }
  }

  /** An element's children, up to its closing tag. */
  function children(tag) {
    while (i < src.length) {
      const ch = src[i];
      if (ch === "{") {
        i++;
        js("}");
        i++;
      } else if (ch === "<") {
        if (src[i + 1] === "/") {
          const end = src.indexOf(">", i);
          i = end < 0 ? src.length : end + 1;
          return;
        }
        element();
      } else i++;
    }
    void tag;
  }

  js(null);
  return { elements, strings };
}

/** The names a TSX file imports from the library: local name → export
 * name; and its namespace imports (`import * as ui`). */
function tsxImports(src) {
  const named = new Map();
  const namespaces = new Set();
  const local = new Set();
  let any = false;
  for (const m of src.matchAll(/import\s+(type\s+)?([\s\S]*?)\s+from\s+["']([^"']+)["']/g)) {
    const [, , what, from] = m;
    const names = [...(what.match(/\{([\s\S]*)\}/)?.[1] ?? "").split(",")]
      .map((s) => s.trim().replace(/^type\s+/, ""))
      .filter(Boolean)
      .map((s) => {
        const [exported, as] = s.split(/\s+as\s+/);
        return [as ?? exported, exported];
      });
    const ns = what.match(/\*\s+as\s+(\w+)/)?.[1];
    if (from === "nsh-longbridge") {
      any = true;
      for (const [as, exported] of names) named.set(as, exported);
      if (ns) namespaces.add(ns);
    } else {
      for (const [as] of names) local.add(as);
      if (ns) local.add(ns);
      const def = what.match(/^(\w+)/)?.[1];
      if (def) local.add(def);
    }
  }
  for (const m of src.matchAll(/(?:function|const|let|class)\s+([A-Z]\w*)/g)) local.add(m[1]);
  return { named, namespaces, local, any };
}

/** The keys of an object literal's top level (`{{ primary: …, "a-b": {
 * light, dark } }}` → `primary`, `a-b`), skipping strings and nested
 * objects. */
function objectKeys(text) {
  const out = [];
  let depth = 0;
  let expectKey = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch === '"' || ch === "'") {
      let j = i + 1;
      while (j < text.length && text[j] !== ch) j += text[j] === "\\" ? 2 : 1;
      if (depth === 1 && expectKey && /^\s*:/.test(text.slice(j + 1))) out.push({ key: text.slice(i + 1, j), offset: i });
      i = j;
      expectKey = false;
    } else if ("{[(".includes(ch)) {
      depth++;
      expectKey = depth === 1;
    } else if ("}])".includes(ch)) depth--;
    else if (ch === "," && depth === 1) expectKey = true;
    else if (depth === 1 && expectKey && /[A-Za-z_$]/.test(ch)) {
      const key = text.slice(i).match(/^[\w$]+/)[0];
      if (/^\s*:/.test(text.slice(i + key.length))) out.push({ key, offset: i });
      i += key.length - 1;
      expectKey = false;
    }
  }
  return out;
}

// ---- Class strings and token names ----

/** The token problems of a class string: a utility naming a token that
 * does not exist (`bg-primay`), in the families tokens are named by. */
function classProblems(value, known) {
  const out = [];
  const families = tokenFamilies();
  for (const raw of value.split(/\s+/).filter(Boolean)) {
    const cls = raw.split(":").pop().replace(/^!/, "");
    // `bg-(--x)`, `leading-(--x)`, `bg-[var(--x)]`: checked with the
    // other `--` names.
    if (cls.includes("--")) continue;
    for (const u of [...COLOR_UTILITIES].sort((a, b) => b.length - a.length)) {
      if (!cls.startsWith(`${u}-`)) continue;
      const name = cls.slice(u.length + 1).replace(/\/[\w.[\]]+$/, "");
      if (known(name) || known(cls)) break;
      if (/^\[/.test(name)) break;
      // Only a name in a token family (`button-…`, `primary…`, `chart-…`)
      // is judged: `bg-blue-500` and `text-center` are Tailwind's own.
      const candidates = [...tokens().keys()].filter((t) => tokenKind(t) === "color" || u === "text");
      const near = closest(name, candidates, 2);
      if (families.has(name.split("-")[0]) || (name.length >= 4 && near)) {
        out.push(`\`${raw}\`: no token \`${name}\`${near ? ` (closest: \`${u}-${near}\`)` : ""}`);
      }
      break;
    }
  }
  return out;
}

let families;
/** The first words of token names: `button`, `primary`, `chart`, ... */
function tokenFamilies() {
  families ??= new Set([...tokens().keys()].filter((t) => tokenKind(t) === "color").map((t) => t.split("-")[0]));
  return families;
}

/** `--name` references in a string: `var(--x)`, `bg-(--x)`. */
const varNames = (value) => [...value.matchAll(/(?:var\(|\()--([a-z][\w-]*)/g)].map((m) => m[1]);

// ---- The check ----

/** Checks `code`; `dir` is the app (its own theme tokens are allowed). */
export function checkUsage({ code, language, dir }) {
  const lang = language ?? detect(code);
  const extra = appTokens(dir);
  const known = (name) => tokenKind(name) !== undefined || extra.has(name);
  if (lang === "json") return themeReport(code, extra);
  return lang === "rust" ? checkRust(code, known) : checkTsx(code, known);
}

function detect(code) {
  const t = code.trim();
  if (t.startsWith("{")) {
    try {
      JSON.parse(t);
      return "json";
    } catch {
      // Not JSON: TSX or Rust.
    }
  }
  if (/\buse\s+\w+(::\w+)*(::\{|::\*|;)|\bfn\s+\w+\s*[(<]|\blet\s+mut\b|\w+\(\)\s*\n?\s*\.\w+\(/.test(code) && !/<[A-Z]\w*[\s/>]/.test(code)) {
    return "rust";
  }
  return "tsx";
}

function themeReport(code, extra) {
  let theme;
  try {
    theme = JSON.parse(code);
  } catch (e) {
    return report([{ line: 1, text: `not JSON: ${e.message}` }], [], "theme file");
  }
  const at = lineIndex(code);
  const problems = checkTheme(theme, extra).map((text) => {
    const name = text.match(/: ([\w-]+) is/)?.[1];
    const offset = name ? code.indexOf(`"${name}"`) : -1;
    return { line: offset < 0 ? 1 : at(offset), text };
  });
  return report(problems, [], "theme file");
}

function checkTsx(code, known) {
  const { elements, strings } = parseTsx(code);
  const imports = tsxImports(code);
  const at = lineIndex(code);
  const { exports } = library();
  const problems = [];
  const unchecked = [];
  const componentNames = [...exports].filter(([, e]) => e.kind === "component").map(([n]) => n);
  let checked = 0;

  for (const el of elements) {
    const line = at(el.offset);
    let name = el.tag;
    let ours;
    const [ns, member] = name.includes(".") ? name.split(".") : [null, null];
    if (ns && imports.namespaces.has(ns)) {
      name = member;
      ours = true;
    } else if (imports.named.has(name)) {
      name = imports.named.get(name);
      ours = true;
    } else if (!imports.any && exports.has(name) && !imports.local.has(name)) {
      // A snippet without imports: a library name is taken as the
      // library's.
      ours = true;
    }
    if (!ours) {
      // `SelectTrigger`, `Tabs.List`: a part API the library does not
      // have, named after one of its components.
      const base = ns ?? name;
      const owner = /^[A-Z]/.test(base) && !imports.local.has(base) && findComponent(base);
      if (owner && (ns ? exports.has(ns) : name !== owner.name && name.startsWith(owner.name) && !exports.has(name))) {
        if (!imports.local.has(name) && (!imports.any || !imports.named.has(base))) {
          problems.push({
            line,
            text: `<${el.tag}>: no such component in nsh-longbridge${partHint(owner, el.tag)}`,
          });
        }
      }
      continue;
    }
    const e = exports.get(name);
    if (!e) {
      // A part API's name (`SelectTrigger`) or a near miss is a mistake;
      // another export (`Icon`) has no row in the index to check it by.
      const owner = findComponent(name);
      const near = closest(name, componentNames);
      if (owner && name.startsWith(owner.name)) {
        problems.push({ line, text: `<${el.tag}>: no such component in nsh-longbridge${partHint(owner, el.tag)}` });
      } else if (near) {
        problems.push({ line, text: `<${el.tag}>: nsh-longbridge has no component \`${name}\` (closest: \`${near}\`)` });
      } else {
        unchecked.push({ line, text: `<${el.tag}>: not in the component index, so its props are not checked` });
      }
      continue;
    }
    if (e.kind !== "component") {
      problems.push({ line, text: `<${el.tag}>: \`${name}\` is a function, not a component` });
      continue;
    }
    const api = apiOf(name);
    if (!api) {
      unchecked.push({ line, text: `<${el.tag}>'s props: no spec documents them` });
      continue;
    }
    checked++;
    if (el.spread) unchecked.push({ line, text: `<${el.tag}> {...spread}: the props it passes` });
    const valid = new Set([...api.props, ...HOST_PROPS, ...JSX_PROPS]);
    for (const attr of el.attributes) {
      const aline = at(attr.offset);
      if (!valid.has(attr.name)) {
        const alias = api.aliases.get(attr.name) ?? COMMON_ALIASES[attr.name];
        const near =
          (alias && valid.has(alias) && alias) ||
          closest(attr.name, [...valid].filter((v) => !HOST_PROPS.includes(v) || v === "class" || v === "style"));
        problems.push({
          line: aline,
          text: `<${el.tag}>: no prop \`${attr.name}\`${near ? ` (closest: \`${near}\`)` : ""}; get_component ${name} lists its props`,
        });
        continue;
      }
      const values = api.values.get(attr.name);
      if (attr.string !== null && values && !values.includes(attr.string)) {
        problems.push({
          line: aline,
          text: `<${el.tag} ${attr.name}="${attr.string}">: \`${attr.name}\` is one of ${values.map((v) => `"${v}"`).join(", ")}`,
        });
      } else if (attr.string !== null && values === null && /^[A-Z]/.test(api.named.get(attr.name) ?? "")) {
        unchecked.push({ line: aline, text: `${attr.name}="${attr.string}": the values of \`${api.named.get(attr.name)}\`` });
      }
      if (attr.name === "tokens" && attr.expression) {
        for (const { key, offset } of objectKeys(code.slice(attr.expression.from, attr.expression.to))) {
          if (!known(key)) problems.push({ line: at(attr.expression.from + offset), text: `tokens: ${unknownToken(key)}` });
        }
      }
    }
  }

  // Class strings: a class attribute's string, or the strings of its
  // expression.
  for (const el of elements) {
    for (const attr of el.attributes) {
      if (!/^(class|classList|\w+Class)$/.test(attr.name)) continue;
      const values =
        attr.string !== null
          ? [{ offset: attr.offset, value: attr.string }]
          : attr.expression
            ? strings.filter((s) => s.offset >= attr.expression.from && s.offset < attr.expression.to)
            : [];
      for (const { offset, value } of values) {
        for (const text of classProblems(value, known)) problems.push({ line: at(offset), text });
      }
    }
  }
  for (const s of strings) {
    for (const name of varNames(s.value)) {
      if (!known(name)) problems.push({ line: at(s.offset), text: `--${name}: ${unknownToken(name)}` });
    }
  }
  for (const m of code.matchAll(/\btoken\(\s*["']([^"']+)["']/g)) {
    if (!known(m[1])) problems.push({ line: at(m.index), text: `token("${m[1]}"): ${unknownToken(m[1])}` });
  }
  if (!elements.length && !strings.length) unchecked.push({ line: 1, text: "no JSX found: pass TSX, Rust (language: rust) or a theme file" });
  return report(problems, unchecked, `${checked} library element${checked === 1 ? "" : "s"}`);
}

/** Where a part API's names go in the library: its component's
 * "Coming from a part-based API" note. */
function partHint(owner, tag) {
  const note = library().bySpec.get(owner.key)?.partNotes.get(tag);
  if (note) return `; in this library ${note.replace(/^Coming from [^:]*:\s*/, "").replace(/[;.]$/, "")} (get_component ${owner.name})`;
  const names = [owner.name, ...owner.parts.filter((p) => /^[A-Z]/.test(p))];
  return names.length === 1
    ? `; \`${owner.name}\` is one component, its parts set by its props (get_component ${owner.name})`
    : `; ${owner.name}'s components are ${names.map((n) => `\`${n}\``).join(", ")} (get_component ${owner.name})`;
}

// ---- Rust ----

function checkRust(code, known) {
  const at = lineIndex(code);
  const { exports, bySpec, types } = library();
  const problems = [];
  const unchecked = [];
  // Builder functions: the specs' (`card()`), and each component's
  // snake-case name.
  const builders = new Map();
  for (const [name, e] of exports) {
    if (e.kind === "component") builders.set(snake(name), e.key);
  }
  for (const [key, a] of bySpec) for (const b of a.builders) builders.set(b, key);
  const imported = [...code.matchAll(/use\s+nsh_longbridge::(\{[^}]*\}|[\w*]+)/g)].map((m) => m[1]);
  const glob = imported.some((i) => i === "*" || /\*/.test(i));
  const names = new Set(imported.flatMap((i) => i.replace(/[{}]/g, "").split(",").map((s) => s.trim())));
  const ours = (fn, offset) =>
    code.slice(Math.max(0, offset - 16), offset).endsWith("nsh_longbridge::") || glob || names.has(fn) || !imported.length;
  let checked = 0;
  const otherMethods = new Set();

  const skipParens = (i) => {
    let depth = 0;
    for (; i < code.length; i++) {
      const ch = code[i];
      if (ch === '"') {
        for (i++; i < code.length && code[i] !== '"'; i++) if (code[i] === "\\") i++;
      } else if (ch === "(") depth++;
      else if (ch === ")" && --depth === 0) return i + 1;
    }
    return i;
  };

  for (const m of code.matchAll(/(?<![.\w])([a-z][a-z0-9_]*)\s*\(/g)) {
    const fn = m[1];
    const key = builders.get(fn);
    if (!key || !ours(fn, m.index) || /fn\s+$/.test(code.slice(Math.max(0, m.index - 4), m.index))) continue;
    const api = bySpec.get(key);
    checked++;
    const valid = new Set([...api.rust, ...RUST_METHODS, ...HOST_PROPS.map(snake)]);
    for (const p of api.props) valid.add(snake(p));
    let i = skipParens(m.index + fn.length);
    for (;;) {
      const next = code.slice(i).match(/^\s*(?:\/\/[^\n]*\s*)*\.([a-z_][a-z0-9_]*)\s*(?:::<[^>]*>)?\s*\(/);
      if (!next) break;
      const method = next[1];
      const offset = i + next[0].indexOf(`.${method}`);
      if (!valid.has(method)) {
        // NSH's own element methods (`.w()`, `.app_class()`) are not in
        // the specs: only a near miss of a setter they name is judged.
        const near = method.length >= 4 && closest(method, [...api.rust, ...[...api.props].map(snake)], method.length < 6 ? 1 : 2);
        if (near && near !== method) {
          problems.push({
            line: at(offset),
            text: `${fn}(): no setter \`.${method}()\` in the spec (closest: \`.${near}()\`); get_component ${key}`,
          });
        } else otherMethods.add(`.${method}()`);
      }
      i = skipParens(i + next[0].length - 1);
    }
  }

  // Enum values: `ButtonVariant::Outlined`.
  for (const m of code.matchAll(/\b([A-Z]\w*)::([A-Z]\w*)\b/g)) {
    const values = types.get(m[1]);
    if (!values) continue;
    const variants = values.map(pascal);
    if (!variants.includes(m[2])) {
      const near = closest(m[2], variants);
      problems.push({ line: at(m.index), text: `${m[1]}::${m[2]}: not a variant (${variants.join(", ")})${near ? `; closest: ${m[1]}::${near}` : ""}` });
    }
  }

  // Strings: classes, `--` names, `ScopeTokens::set("name", …)`.
  for (const m of code.matchAll(/\.(\w*class)\(\s*"((?:[^"\\]|\\.)*)"/g)) {
    for (const text of classProblems(m[2], known)) problems.push({ line: at(m.index), text });
  }
  for (const m of code.matchAll(/"((?:[^"\\]|\\.)*)"/g)) {
    for (const name of varNames(m[1])) {
      if (!known(name)) problems.push({ line: at(m.index), text: `--${name}: ${unknownToken(name)}` });
    }
  }
  for (const m of code.matchAll(/\.set\(\s*"([\w-]+)"/g)) {
    if (!known(m[1])) problems.push({ line: at(m.index), text: `.set("${m[1]}", …): ${unknownToken(m[1])}` });
  }
  if (otherMethods.size) {
    unchecked.push({ line: 1, text: `${[...otherMethods].join(", ")}: not in the specs (NSH's own element methods are not checked)` });
  }
  if (!checked) unchecked.push({ line: 1, text: "no builder of the library found (`button()`, `select()`, …)" });
  if (!imported.length && checked) {
    unchecked.push({ line: 1, text: "no `use nsh_longbridge::…`: every builder of a library name was taken as the library's" });
  }
  return report(problems, unchecked, `${checked} builder${checked === 1 ? "" : "s"}`);
}

// ---- Report ----

function report(problems, unchecked, what) {
  const unique = (list) => {
    const seen = new Set();
    return list
      .sort((a, b) => a.line - b.line)
      .filter((p) => {
        const k = `${p.line}:${p.text}`;
        return !seen.has(k) && seen.add(k);
      });
  };
  const p = unique(problems);
  const u = unique(unchecked);
  const lines = [
    p.length
      ? `${p.length} problem${p.length === 1 ? "" : "s"} (${what} checked against the specs).`
      : `No problems: ${what} checked against the specs.`,
  ];
  if (p.length) lines.push("", ...p.map((x) => `- line ${x.line}: ${x.text}`));
  if (u.length) lines.push("", "Not checked:", ...u.map((x) => `- line ${x.line}: ${x.text}`));
  return { text: lines.join("\n"), problems: p, unchecked: u };
}



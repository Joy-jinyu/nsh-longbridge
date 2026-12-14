// Theme files (`themes/*.json`): checking one against the token names and
// kinds, and making one from a few values.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { THEMES, ToolError, closest, isObject, presets, read, seeds, tokenKind, tokens } from "./data.mjs";

// CSS named colors are a closed set. A bare word such as "false" or
// "primray" cannot double as a color.
const NAMED_COLORS = new Set(`
  transparent currentcolor aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue
  blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue
  darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid
  darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink
  deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold
  goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush
  lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey
  lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow
  lime limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen
  mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin
  navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise
  palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red rosybrown royalblue
  saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue slategray slategrey snow
  springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen
`.trim().split(/\s+/));
const COLOR = /^(?:#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})|(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix)\(\s*\S.*\)|var\(--[\w-]+\))$/i;
const LENGTH = /^(-?\d*\.?\d+(px|rem)|0|calc\(.*\)|min\(.*\)|max\(.*\)|clamp\(.*\)|var\(--[\w-]+\))$/i;
const NUMBER = /^(-?\d*\.?\d+|calc\(.*\)|min\(.*\)|max\(.*\)|clamp\(.*\)|var\(--[\w-]+\))$/i;

/** Why `value` cannot be token `name`'s, or `null`. */
function badValue(name, kind, value, extra = new Set()) {
  if (Number.isFinite(value) && (kind === "number" || kind === "length")) return null;
  if (typeof value !== "string") return `${name} expects a ${kind} value`;
  const v = value.trim();
  if (kind === "color" && !NAMED_COLORS.has(v.toLowerCase()) && !COLOR.test(v)) return `${name} is a color: "${v}" is not one`;
  if (kind === "length" && !LENGTH.test(v)) return `${name} is a length (px or rem): "${v}" is not one`;
  if (kind === "number" && !NUMBER.test(v)) return `${name} is a number: "${v}" is not one`;
  if (kind === "font" && !v) return `${name} is a font family: it is empty`;
  for (const [, ref] of v.matchAll(/var\(\s*--([\w-]+)/g)) {
    const target = tokenKind(ref);
    if (!target && !extra.has(ref)) return `${name} references an unknown token. ${unknownToken(ref)}`;
    if (target && target !== kind && (v.startsWith("var(") || kind === "color" || target === "color")) {
      return `${name} is a ${kind} but references ${ref}, a ${target}`;
    }
  }
  return null;
}

/** The suggestion for an unknown token name. */
export function unknownToken(name) {
  const near = closest(name, tokens().keys());
  return `${name} is not a token${near ? ` (closest: ${near})` : ""}`;
}

/** The problems of a theme file's `cssVars`: unknown names, a color
 * outside `light` / `dark`, a length or number in them, values of the
 * wrong kind. `extra` names the app's own tokens, which are allowed. */
export function checkTheme(theme, extra = new Set()) {
  const problems = [];
  const vars = theme?.cssVars;
  if (!isObject(vars)) return [{ text: 'A theme file needs a "cssVars" object.' }];
  for (const [part, entries] of Object.entries(vars)) {
    const issue = (message, name) => problems.push({ part, name, text: `cssVars.${part}: ${message}` });
    if (!["theme", "light", "dark"].includes(part)) {
      issue("a theme file's sections are theme, light and dark");
      continue;
    }
    if (!isObject(entries)) {
      issue("expected an object of token values");
      continue;
    }
    for (const [name, value] of Object.entries(entries)) {
      const kind = tokenKind(name);
      if (!kind) {
        if (!extra.has(name)) issue(unknownToken(name), name);
        continue;
      }
      if (kind === "color" && part === "theme") issue(`${name} is a color: it goes in light and dark`, name);
      if (kind !== "color" && part !== "theme") issue(`${name} is a ${kind}: it goes in theme`, name);
      const bad = badValue(name, kind, value, extra);
      if (bad) issue(bad, name);
    }
  }
  return problems;
}

/** A length as a theme file writes it: a number is points (`px`). */
const length = (v) => (typeof v === "number" ? `${v}px` : String(v));

/** Relative luminance for opaque hex colors. OKLCH's L cubed is
 * exact for neutral colors and an estimate for chromatic ones. */
function luminance(color) {
  const v = String(color).trim().toLowerCase();
  const ok = v.match(/^oklch\(\s*([\d.]+)(%?)/);
  if (ok) return (Number(ok[1]) / (ok[2] ? 100 : 1)) ** 3;
  let hex = v.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/)?.[1];
  if (!hex) return null;
  if (hex.length === 3) hex = [...hex].map((c) => c + c).join("");
  const [r, g, b] = [0, 2, 4].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** A theme file from `tokens` (name → value; a color may be
 * `{ light, dark }`), over a preset when one is named. A color whose
 * `-foreground` is a token and is not given gets a near-white or
 * near-black one, whichever reads on it. */
export function createTheme({ name, preset, tokens: given = {} }) {
  const problems = [];
  const notes = [];
  let base = { cssVars: {} };
  if (preset) {
    if (!presets().includes(preset)) throw new ToolError(`No preset "${preset}": ${presets().join(", ")}`);
    if (preset === "default") throw new ToolError('"default" is every token at its default: start from nothing instead');
    base = JSON.parse(read(join(THEMES, `${preset}.json`)));
  }
  const vars = {
    theme: { ...(base.cssVars.theme ?? {}) },
    light: { ...(base.cssVars.light ?? {}) },
    dark: { ...(base.cssVars.dark ?? {}) },
  };
  for (const [token, value] of Object.entries(given)) {
    const kind = tokenKind(token);
    if (!kind) {
      problems.push(unknownToken(token));
      continue;
    }
    if (kind === "color") {
      const both = isObject(value);
      if (both && (value.light === undefined || value.dark === undefined || Object.keys(value).length !== 2)) {
        problems.push(`${token}: a color is one value or { "light", "dark" }`);
        continue;
      }
      const light = both ? value.light : value;
      const dark = both ? value.dark : value;
      for (const [mode, v] of [["light", light], ["dark", dark]]) {
        const bad = badValue(token, kind, v);
        if (bad) problems.push(bad);
        else vars[mode][token] = v.trim();
      }
    } else {
      const bad = badValue(token, kind, value);
      if (bad) problems.push(bad);
      else vars.theme[token] = kind === "length" ? length(value) : String(value);
    }
  }
  if (problems.length) {
    throw new ToolError(`The theme was not made:\n${[...new Set(problems)].map((p) => `- ${p}`).join("\n")}`);
  }
  // The text on a color that was given without it.
  for (const token of Object.keys(given)) {
    const fg = `${token}-foreground`;
    if (tokenKind(token) !== "color" || tokenKind(fg) !== "color" || fg in given) continue;
    for (const mode of ["light", "dark"]) {
      const l = luminance(vars[mode][token]);
      if (l === null) {
        notes.push(`${fg} (${mode}) is left as it was: the tool reads #hex and oklch() colors only`);
        continue;
      }
      // Near mid-gray neither of the usual inks reaches 4.5:1.
      if ((l + 0.05) / (0.205 ** 3 + 0.05) >= 4.5) vars[mode][fg] = "oklch(0.205 0 0)";
      else if ((0.985 ** 3 + 0.05) / (l + 0.05) >= 4.5) vars[mode][fg] = "oklch(0.985 0 0)";
      else vars[mode][fg] = (l + 0.05) / 0.05 > 1.05 / (l + 0.05) ? "#000" : "#fff";
    }
  }
  const cssVars = Object.fromEntries(Object.entries(vars).filter(([, v]) => Object.keys(v).length));
  const theme = { name: name ?? (preset ? `nsh-longbridge ${preset}, edited` : "app theme"), cssVars };
  const after = checkTheme(theme);
  if (after.length) throw new ToolError(after.map((problem) => problem.text).join("\n"));
  return { theme, notes };
}

/** The seed tier and the semantic colors, for the tool's description. */
export function seedSummary() {
  const colors = [...tokens()].filter(([n, k]) => k === "color" && !n.includes("-") && !/^chart/.test(n)).map(([n]) => n);
  return { seeds: seeds(), colors };
}

/** The tokens an app's own theme file adds, from its `nsh.json` `"theme"`. */
export function appTokens(dir) {
  const out = new Set();
  try {
    const config = JSON.parse(read(join(dir, "nsh.json")));
    if (typeof config.theme !== "string") return out;
    const path = join(dir, config.theme);
    if (!existsSync(path)) return out;
    const vars = JSON.parse(read(path)).cssVars ?? {};
    for (const part of Object.values(vars)) for (const name of Object.keys(part ?? {})) out.add(name);
  } catch {
    // No app here, or not one this tool can read: no tokens of its own.
  }
  return out;
}

// Theme files (`themes/*.json`): checking one against the token names and
// kinds, and making one from a few values.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { THEMES, closest, presets, read, seeds, tokenKind, tokens } from "./data.mjs";

const COLOR = /^(#[0-9a-f]{3,8}|(rgb|rgba|hsl|hsla|hwb|lab|lch|oklab|oklch|color|color-mix)\(.*\)|var\(--[\w-]+\)|transparent|currentcolor|[a-z]+)$/i;
const LENGTH = /^(-?\d*\.?\d+(px|rem)|0|calc\(.*\)|min\(.*\)|max\(.*\)|clamp\(.*\)|var\(--[\w-]+\))$/i;
const NUMBER = /^(-?\d*\.?\d+|calc\(.*\)|min\(.*\)|max\(.*\)|clamp\(.*\)|var\(--[\w-]+\))$/i;

/** Why `value` cannot be token `name`'s, or `null`. */
function badValue(name, kind, value) {
  const v = String(value).trim();
  if (kind === "color" && !COLOR.test(v)) return `${name} is a color: "${v}" is not one`;
  if (kind === "length" && !LENGTH.test(v)) return `${name} is a length (px or rem): "${v}" is not one`;
  if (kind === "number" && !NUMBER.test(v)) return `${name} is a number: "${v}" is not one`;
  if (kind === "font" && !v) return `${name} is a font family: it is empty`;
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
  if (!vars || typeof vars !== "object") return ['a theme file is { "name", "cssVars": { "theme", "light", "dark" } }'];
  for (const [part, entries] of Object.entries(vars)) {
    if (!["theme", "light", "dark"].includes(part)) {
      problems.push(`cssVars.${part}: a theme file's sections are theme, light and dark`);
      continue;
    }
    for (const [name, value] of Object.entries(entries ?? {})) {
      const kind = tokenKind(name);
      if (!kind) {
        if (!extra.has(name)) problems.push(`cssVars.${part}: ${unknownToken(name)}`);
        continue;
      }
      if (kind === "color" && part === "theme") problems.push(`cssVars.theme: ${name} is a color: it goes in light and dark`);
      if (kind !== "color" && part !== "theme") problems.push(`cssVars.${part}: ${name} is a ${kind}: it goes in theme`);
      const bad = badValue(name, kind, value);
      if (bad) problems.push(`cssVars.${part}: ${bad}`);
    }
  }
  return problems;
}

/** A length as a theme file writes it: a number is points (`px`). */
const length = (v) => (typeof v === "number" ? `${v}px` : String(v));

/** The relative luminance of a color the tool can read (`#rgb`,
 * `#rrggbb`, `oklch(L …)`), or `null`. */
function lightness(color) {
  const v = String(color).trim().toLowerCase();
  const ok = v.match(/^oklch\(\s*([\d.]+)(%?)/);
  if (ok) return Number(ok[1]) / (ok[2] ? 100 : 1);
  let hex = v.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/)?.[1];
  if (!hex) return null;
  if (hex.length === 3) hex = [...hex].map((c) => c + c).join("");
  const [r, g, b] = [0, 2, 4].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  // Perceptual lightness of the luminance, comparable with oklch's L.
  return Math.cbrt(0.2126 * r + 0.7152 * g + 0.0722 * b);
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
    if (!presets().includes(preset)) throw new Error(`No preset "${preset}": ${presets().join(", ")}`);
    if (preset === "default") throw new Error('"default" is every token at its default: start from nothing instead');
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
      const both = value !== null && typeof value === "object";
      if (both && (value.light === undefined || value.dark === undefined)) {
        problems.push(`${token}: a color is one value or { "light", "dark" }`);
        continue;
      }
      const light = both ? value.light : value;
      const dark = both ? value.dark : value;
      for (const v of [light, dark]) {
        const bad = badValue(token, kind, v);
        if (bad) problems.push(bad);
      }
      vars.light[token] = String(light);
      vars.dark[token] = String(dark);
    } else {
      if (value !== null && typeof value === "object") {
        problems.push(`${token} is a ${kind}: one value, not light and dark`);
        continue;
      }
      const v = kind === "length" ? length(value) : String(value);
      const bad = badValue(token, kind, v);
      if (bad) problems.push(bad);
      vars.theme[token] = v;
    }
  }
  if (problems.length) {
    const err = new Error(`The theme was not made:\n${problems.map((p) => `- ${p}`).join("\n")}`);
    err.problems = problems;
    throw err;
  }
  // The text on a color that was given without it.
  for (const token of Object.keys(given)) {
    const fg = `${token}-foreground`;
    if (tokenKind(token) !== "color" || tokenKind(fg) !== "color" || fg in given) continue;
    for (const mode of ["light", "dark"]) {
      const l = lightness(vars[mode][token]);
      if (l === null) {
        notes.push(`${fg} (${mode}) is left as it was: the tool reads #hex and oklch() colors only`);
        continue;
      }
      vars[mode][fg] = l > 0.6 ? "oklch(0.205 0 0)" : "oklch(0.985 0 0)";
    }
  }
  const cssVars = Object.fromEntries(Object.entries(vars).filter(([, v]) => Object.keys(v).length));
  const theme = { name: name ?? (preset ? `nsh-longbridge ${preset}, edited` : "app theme"), cssVars };
  const after = checkTheme(theme);
  if (after.length) throw new Error(after.join("\n"));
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

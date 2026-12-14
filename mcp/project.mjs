// The app the server runs for: which revision of the library it pins, and
// the edits that make it depend on the library (`add_to_project`), as
// README's "Install" says: `nsh.json` `"dependencies"` for a TSX app, the
// crate in `Cargo.toml` for a Rust one, pinned to a commit.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { REPOSITORY, ROOT, ToolError, isObject } from "./data.mjs";

const PACKAGE = "nsh-longbridge";
const GITHUB = "longbridge/nsh-longbridge";
const SHA = /^[0-9a-f]{7,40}$/;

let served;
/** The commit of the docs this server serves: `NSH_LONGBRIDGE_REV`; the
 * commit npm installed (`npx -y github:…#<rev>` records it in the
 * `.package-lock.json` beside the package); or the checkout's `HEAD`.
 * `null` when none says. */
export function servedRevision() {
  if (served !== undefined) return served;
  served = null;
  const env = process.env.NSH_LONGBRIDGE_REV;
  if (env && SHA.test(env)) return (served = env);
  try {
    const lock = JSON.parse(readFileSync(join(ROOT, "..", ".package-lock.json"), "utf8"));
    for (const [path, entry] of Object.entries(lock.packages ?? {})) {
      const rev = String(entry.resolved ?? "").match(/nsh-longbridge(?:\.git)?#([0-9a-f]{40})$/)?.[1];
      if (rev && resolve(ROOT, "..", "..", path) === ROOT) return (served = rev);
    }
  } catch {
    // Not installed by npm.
  }
  try {
    const rev = execFileSync("git", ["rev-parse", "HEAD"], { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
    if (SHA.test(rev)) served = rev;
  } catch {
    // Not a checkout, or no git.
  }
  return served;
}

const readText = (path) => (existsSync(path) ? readFileSync(path, "utf8") : null);

/** The library's revision `dir`'s lock files pin: `Cargo.lock` (a Rust
 * app's Git dependency) or `nsh.lock` (a TSX app's), looked for in `dir`
 * and the directories above it. */
export function pinnedRevision(dir) {
  for (let d = resolve(dir); ; d = dirname(d)) {
    const cargo = readText(join(d, "Cargo.lock"));
    if (cargo) {
      for (const block of cargo.split(/\n(?=\[\[package\]\])/)) {
        if (!new RegExp(`^name = "${PACKAGE}"$`, "m").test(block)) continue;
        const rev = block.match(/^source = "git\+[^"#]*#([0-9a-f]{40})"$/m)?.[1];
        if (rev) return { rev, file: join(d, "Cargo.lock") };
      }
    }
    const nsh = readText(join(d, "nsh.lock"));
    if (nsh) {
      try {
        const entry = JSON.parse(nsh).packages?.find((p) => p?.name === PACKAGE && typeof p.commit === "string" && SHA.test(p.commit));
        if (entry) return { rev: entry.commit, file: join(d, "nsh.lock") };
      } catch {
        // Not a lock this tool reads.
      }
    }
    if (dirname(d) === d) return null;
  }
}

const sameRev = (a, b) => a.startsWith(b) || b.startsWith(a);

/** A note for a tool's result when the app pins another revision of the
 * library than the docs served, or `null`. */
export function versionNote(dir) {
  const pinned = pinnedRevision(dir);
  const rev = servedRevision();
  if (!pinned || !rev || sameRev(pinned.rev, rev)) return null;
  return [
    `Note: this app pins nsh-longbridge at ${pinned.rev.slice(0, 12)} (${pinned.file}), but these docs are of ${rev.slice(0, 12)}.`,
    `Serve the matching docs: \`npx -y github:${GITHUB}#${pinned.rev}\` in the app's .mcp.json.`,
  ].join("\n");
}

// ---- Edits ----

/** `Cargo.toml` with the library in `[dependencies]` at `rev`. */
function cargoEdit(text, rev) {
  const line = `${PACKAGE} = { git = "${REPOSITORY}", rev = "${rev}" }`;
  const lines = text.split("\n");
  const header = (l) => /^\s*\[/.test(l);
  const start = lines.findIndex((l) => /^\s*\[dependencies\]\s*(#.*)?$/.test(l));
  if (lines.some((l) => new RegExp(`^\\s*\\[dependencies\\.${PACKAGE}\\]`).test(l))) {
    return { error: `[dependencies.${PACKAGE}] is a table of its own: write \`${line}\` in its place by hand` };
  }
  if (start < 0) {
    const body = text.endsWith("\n") || !text ? text : `${text}\n`;
    return { text: `${body}\n[dependencies]\n${line}\n`, before: null, line };
  }
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i++) {
    if (header(lines[i])) {
      end = i;
      break;
    }
  }
  for (let i = start + 1; i < end; i++) {
    if (new RegExp(`^\\s*${PACKAGE}\\s*=`).test(lines[i])) {
      if (lines[i].trim() === line) return { text, before: lines[i], line };
      if (!lines[i].includes("}") && lines[i].includes("{")) {
        return { error: `${PACKAGE}'s entry spans several lines: write \`${line}\` in its place by hand` };
      }
      const before = lines[i];
      lines[i] = line;
      return { text: lines.join("\n"), before, line };
    }
  }
  // After the section's last entry.
  let at = end;
  while (at > start + 1 && !lines[at - 1].trim()) at--;
  lines.splice(at, 0, line);
  return { text: lines.join("\n"), before: null, line };
}

/** `nsh.json` with the library in `"dependencies"` at `rev`, keeping its
 * indentation. */
function nshJsonEdit(text, rev) {
  let config;
  try {
    config = JSON.parse(text);
  } catch {
    return { error: "nsh.json is not valid JSON." };
  }
  if (config.dependencies !== undefined && !isObject(config.dependencies)) {
    return { error: "nsh.json requires an object for dependencies." };
  }
  const entry = { github: GITHUB, rev };
  const before = config.dependencies?.[PACKAGE];
  if (JSON.stringify(before) === JSON.stringify(entry)) return { text, before, line: entry };
  config.dependencies = { ...(config.dependencies ?? {}), [PACKAGE]: entry };
  const indent = text.match(/^[ \t]+(?=")/m)?.[0] ?? "  ";
  return { text: `${JSON.stringify(config, null, indent)}${text.endsWith("\n") ? "\n" : ""}`, before: before ?? null, line: entry };
}

/** The app's shape, read from its files: TSX (`nsh.json` without
 * `"rust"`), Rust (`nsh.json` with `"rust"` crates, or a `Cargo.toml`
 * alone). */
function shape(dir) {
  const nshJson = readText(join(dir, "nsh.json"));
  const files = [];
  if (nshJson !== null) {
    let config = {};
    try {
      config = JSON.parse(nshJson);
    } catch {
      // Reported by the edit.
    }
    if (!isObject(config)) throw new ToolError("nsh.json must contain an object.");
    const crates = typeof config.rust === "string" ? [config.rust] : config.rust ?? [];
    if (!Array.isArray(crates) || crates.some((c) => typeof c !== "string" || !c.trim())) {
      throw new ToolError("nsh.json must name one or more crate directories in rust.");
    }
    if (crates.length) {
      for (const c of crates) files.push({ kind: "cargo", path: join(dir, c, "Cargo.toml") });
      return { mode: "rust", files };
    }
    return { mode: "tsx", files: [{ kind: "nsh", path: join(dir, "nsh.json") }] };
  }
  if (existsSync(join(dir, "Cargo.toml"))) return { mode: "rust", files: [{ kind: "cargo", path: join(dir, "Cargo.toml") }] };
  return { mode: null, files: [] };
}

/** The edits that make the app in `dir` depend on the library at `rev`
 * (the served revision by default), written when `apply`. */
export function addToProject({ dir, rev, apply }) {
  const app = resolve(dir);
  if (!existsSync(app)) throw new ToolError(`No directory ${app}`);
  const target = rev ?? servedRevision();
  if (!target) {
    throw new ToolError("The revision of these docs is not known (not installed from GitHub by npm, nor a checkout): pass rev, a commit of longbridge/nsh-longbridge");
  }
  if (!SHA.test(target)) throw new ToolError(`rev is a commit (hex): ${target}`);
  const { mode, files } = shape(app);
  if (!mode) {
    throw new ToolError(`${app} has no nsh.json or Cargo.toml: create the app first (\`nsh new\`), then add the library`);
  }
  const out = [`App: ${app} (${mode === "tsx" ? "TSX" : "Rust"}). nsh-longbridge at ${target}.`, ""];
  if (existsSync(join(app, "package.json"))) {
    out.push("package.json: left as it is (nsh resolves the library from nsh.json or Cargo.toml, not npm).", "");
  }
  const edits = [];
  let failed = 0;
  for (const f of files) {
    const shown = relative(app, f.path) || f.path;
    const text = readText(f.path);
    if (text === null) {
      out.push(`${shown}: missing (nsh.json "rust" names it)`);
      failed++;
      continue;
    }
    const edit = f.kind === "cargo" ? cargoEdit(text, target) : nshJsonEdit(text, target);
    if (edit.error) {
      out.push(`${shown}: ${edit.error}`);
      failed++;
      continue;
    }
    const wanted = f.kind === "cargo" ? edit.line : `"${PACKAGE}": ${JSON.stringify(edit.line)}`;
    if (edit.text === text) {
      out.push(`${shown}: already depends on nsh-longbridge at this commit (${wanted})`);
      continue;
    }
    edits.push({ path: f.path, text: edit.text });
    const before = edit.before ? ` (was ${typeof edit.before === "string" ? edit.before.trim() : JSON.stringify(edit.before)})` : "";
    out.push(`${shown}: ${f.kind === "cargo" ? "[dependencies]" : '"dependencies"'} gets ${wanted}${before}`);
  }
  // A missing or unsupported crate in a multi-crate app should not
  // leave the other manifests pinned to a different revision.
  if (failed) return { text: ["No files written.", ...out].join("\n"), failed };
  if (apply) for (const edit of edits) writeFileSync(edit.path, edit.text);
  const changed = edits.length;
  out.push("");
  if (mode === "tsx") {
    out.push(
      `Then: nsh.lock pins what nsh resolves; \`nsh add github:${GITHUB} --rev ${target}\` makes the same edit and writes the lock. Import components from "nsh-longbridge": import { Button } from "nsh-longbridge";`,
    );
  } else {
    out.push("Then: `use nsh_longbridge::*;` in the Rust code (Cargo.lock pins the commit on the next build); TSX in the app imports from \"nsh-longbridge\" as well.");
  }
  out.push(`The MCP server at the same commit: { "command": "npx", "args": ["-y", "github:${GITHUB}#${target}"] }`);
  if (!apply && changed) out.unshift("Dry run: nothing written; apply: true writes these edits.", "");
  if (apply && changed) out.unshift(`Written: ${changed} file${changed === 1 ? "" : "s"}.`, "");
  return { text: out.join("\n"), failed };
}

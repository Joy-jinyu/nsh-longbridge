#!/usr/bin/env node
// An MCP server (stdio) for coding agents building apps with nsh-longbridge.
// Besides looking up what the agent skill holds (the components, each one's
// reference and full spec, the tokens, the themes and the rules), it acts on
// the app: it checks code against the specs (`check_usage`), adds the
// library to the app pinned to a commit (`add_to_project`), makes theme files
// (`create_theme`), and says when the app pins another revision than the
// docs served.
//
//   npx -y github:longbridge/nsh-longbridge#<commit>   (an app's .mcp.json)
//   node mcp/server.mjs                                 (in this repository)
//
// It reads only the files this repository already generates and checks
// (`cargo test --test skill`, `--test tokens`, `--test api`): the skill's
// references, the component specs, `docs/tokens.md` and `themes/*.json`; it
// keeps no copy of its own. No dependencies: Node 18 or later.
//
// Protocol: MCP over stdio, JSON-RPC 2.0, one message per line (stdin in,
// stdout out, logs on stderr). Tools only: `initialize`, `tools/list`,
// `tools/call`, `ping`.

import { join } from "node:path";
import { createInterface } from "node:readline";
import { checkUsage } from "./check.mjs";
import {
  REFERENCES,
  ROOT,
  SKILL,
  SPECS,
  THEMES,
  components,
  findComponent,
  lower,
  markdown,
  presets,
  read,
  tokenTable,
} from "./data.mjs";
import { addToProject, servedRevision, versionNote } from "./project.mjs";
import { createTheme, seedSummary } from "./theme.mjs";

const PROTOCOLS = ["2025-06-18", "2025-03-26", "2024-11-05"];
const version = JSON.parse(read(join(ROOT, "package.json"))).version;

const componentList = () =>
  components()
    .map((c) => `- ${c.name}${c.parts.length ? ` (${c.parts.join(", ")})` : ""}: ${c.for}`)
    .join("\n");

const dirOf = (dir) => (dir ? String(dir) : process.cwd());

// ---- Tools ----

const TOOLS = [
  {
    name: "list_components",
    description:
      "Every nsh-longbridge component with its parts and what it is for. Start here before building UI: use a library component wherever one fits.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    run: () => `${components().length} components. get_component gives one's props, events, parts and examples.\n\n${componentList()}`,
  },
  {
    name: "search_components",
    description:
      "Find components by what they are for (\"date range\", \"status pill\", \"confirm delete\"): matches names, uses and the references' text, best first, with what to use instead.",
    inputSchema: {
      type: "object",
      properties: { query: { type: "string", description: "Words describing the UI needed" } },
      required: ["query"],
      additionalProperties: false,
    },
    run: ({ query }) => {
      const words = lower(query).split(/[^a-z0-9]+/).filter((w) => w.length > 1);
      if (!words.length) throw new Error("query has no words");
      const scored = components()
        .map((c) => {
          const head = lower(`${c.name} ${c.parts.join(" ")}`);
          const uses = lower(c.for);
          const body = lower(read(join(REFERENCES, `${c.key}.md`)));
          let score = 0;
          for (const w of words) {
            if (head.includes(w)) score += 10;
            if (uses.includes(w)) score += 5;
            if (body.includes(w)) score += 1;
          }
          return { c, score };
        })
        .filter((s) => s.score > 0)
        .sort((a, b) => b.score - a.score)
        .slice(0, 8);
      if (!scored.length) return `No component matches "${query}". list_components lists them all.`;
      return scored
        .map(({ c }) => `## ${c.name}\nFor: ${c.for}\nNot for: ${c.notFor}`)
        .join("\n\n");
    },
  },
  {
    name: "get_component",
    description:
      "One component's reference: usage, when not to use it, its props, events, parts and examples in TSX and Rust. full: true gives its whole spec instead (look, states, tokens, decisions).",
    inputSchema: {
      type: "object",
      properties: {
        name: { type: "string", description: "A component or part name (Select, SelectItem), case-insensitive" },
        full: { type: "boolean", description: "The whole spec rather than the reference" },
      },
      required: ["name"],
      additionalProperties: false,
    },
    run: ({ name, full }) => {
      const c = findComponent(name);
      if (!c) throw new Error(`No component "${name}". list_components lists them all.`);
      return full ? read(join(SPECS, `${c.key}.md`)) : markdown(join(REFERENCES, `${c.key}.md`));
    },
  },
  {
    name: "get_tokens",
    description:
      "Theme tokens. With component: its tokens, their derived defaults and values. With preset: that theme file (a cssVars object an app's nsh.json \"theme\" can start from). With neither: how theming works (tiers, scopes, theme files) and the presets.",
    inputSchema: {
      type: "object",
      properties: {
        component: { type: "string", description: "A component name" },
        preset: { type: "string", description: "A theme preset: default, compact, a color preset" },
      },
      additionalProperties: false,
    },
    run: ({ component, preset }) => {
      if (preset) {
        const p = lower(preset);
        if (!presets().includes(p)) throw new Error(`No preset "${preset}": ${presets().join(", ")}`);
        return read(join(THEMES, `${p}.json`));
      }
      if (component) {
        const c = findComponent(component);
        if (!c) throw new Error(`No component "${component}". list_components lists them all.`);
        const table = tokenTable(c.key);
        if (!table) return `${c.name} declares no tokens of its own.`;
        return `# ${c.name} tokens\n\nSet them in the app's theme file, or for one region in a ThemeScope.\n\n${table}`;
      }
      return `${markdown(join(REFERENCES, "theming.md"))}\n\n## Presets\n\n${presets().join(", ")}: get_tokens with preset gives one.`;
    },
  },
  {
    name: "check_usage",
    description:
      "Check code that uses nsh-longbridge against its specs before running it: TSX (JSX tags and their props, events and string values), Rust builder chains (setters, enum variants), or a theme file. Reports, with line numbers, every component, prop, event, value and token name the specs do not define, with the closest one that they do, and lists what it could not judge.",
    inputSchema: {
      type: "object",
      properties: {
        code: { type: "string", description: "A file or a snippet" },
        language: { type: "string", enum: ["tsx", "rust", "json"], description: "Guessed when left out" },
        dir: { type: "string", description: "The app, whose own theme tokens are allowed (default: the server's working directory)" },
      },
      required: ["code"],
      additionalProperties: false,
    },
    run: ({ code, language, dir }) => checkUsage({ code: String(code), language, dir: dirOf(dir) }).text,
  },
  {
    name: "add_to_project",
    description:
      "Make an NSH app depend on nsh-longbridge, pinned to the commit of these docs: nsh.json \"dependencies\" for a TSX app, Cargo.toml for a Rust one (nsh.json \"rust\" crates, or a crate alone). Returns the exact edits; apply: true writes them (only those files, idempotently).",
    inputSchema: {
      type: "object",
      properties: {
        dir: { type: "string", description: "The app's directory (default: the server's working directory)" },
        apply: { type: "boolean", description: "Write the edits (default: only return them)" },
        rev: { type: "string", description: "Another commit of longbridge/nsh-longbridge to pin (default: the docs')" },
      },
      additionalProperties: false,
    },
    run: ({ dir, apply, rev }) => {
      const { text, failed } = addToProject({ dir: dirOf(dir), apply: apply === true, rev });
      if (failed) throw new Error(text);
      return text;
    },
  },
  {
    name: "create_theme",
    description: (() => {
      const { seeds, colors } = seedSummary();
      return `Make a theme file (themes/*.json's format, for nsh.json "theme") from a few tokens, checked against the token names and kinds: unknown names and values of the wrong kind are errors. Seeds move everything: ${seeds.join(", ")}; semantic colors: ${colors.join(", ")}; text tiers (text-sm, ...) and component tokens too. A color is one value or { light, dark }; a length is a number of points or a px / rem string. A color given without its -foreground gets a readable one.`;
    })(),
    inputSchema: {
      type: "object",
      properties: {
        tokens: {
          type: "object",
          description: 'Token → value: { "primary": { "light": "#2563eb", "dark": "#60a5fa" }, "radius": 6, "control-height": 28 }',
          additionalProperties: true,
        },
        preset: { type: "string", description: "A preset to start from (a color preset, compact)" },
        name: { type: "string", description: "The theme's name" },
      },
      required: ["tokens"],
      additionalProperties: false,
    },
    run: ({ tokens, preset, name }) => {
      const { theme, notes } = createTheme({ tokens: tokens ?? {}, preset, name });
      const text = `${JSON.stringify(theme, null, 2)}\n`;
      return notes.length ? `${text}\n${notes.map((n) => `Note: ${n}`).join("\n")}` : text;
    },
  },
  {
    name: "get_rules",
    description:
      "The rules for building with nsh-longbridge: the library is the app's ui layer, forms are Fields, looks change through tokens, composition, testing. Read once before writing screens.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    run: () =>
      read(join(SKILL, "SKILL.md"))
        .replace(/^---[\s\S]*?---\n+/, "")
        .replace(/\]\(references\/([\w-]+)\.md\)/g, "] (get_component $1)"),
  },
];

// ---- Protocol ----

const send = (message) => process.stdout.write(`${JSON.stringify(message)}\n`);
const reply = (id, result) => send({ jsonrpc: "2.0", id, result });
const fail = (id, code, message) => send({ jsonrpc: "2.0", id, error: { code, message } });

function handle(message) {
  const { id, method, params } = message;
  const request = id !== undefined && id !== null;
  switch (method) {
    case "initialize": {
      const asked = params?.protocolVersion;
      return reply(id, {
        protocolVersion: PROTOCOLS.includes(asked) ? asked : PROTOCOLS[0],
        capabilities: { tools: {} },
        serverInfo: { name: "nsh-longbridge", version, ...(servedRevision() ? { revision: servedRevision() } : {}) },
        instructions:
          "nsh-longbridge is an NSH component library for TSX and Rust apps. Before building UI, call get_rules once, then list_components or search_components; never invent an API: look it up with get_component, and run check_usage on the code you write. add_to_project adds the library to an app; create_theme makes its theme file.",
      });
    }
    case "ping":
      return request && reply(id, {});
    case "tools/list":
      return reply(id, {
        tools: TOOLS.map(({ name, description, inputSchema }) => ({ name, description, inputSchema })),
      });
    case "tools/call": {
      const tool = TOOLS.find((t) => t.name === params?.name);
      if (!tool) return fail(id, -32602, `No tool ${String(params?.name)}`);
      const args = params?.arguments ?? {};
      // Every result says when the app pins another revision than these
      // docs (add_to_project's app is the one it was given).
      const note = () => versionNote(dirOf(tool.name === "add_to_project" ? args.dir : undefined));
      const text = (body) => {
        const n = note();
        return n ? `${body}\n\n${n}` : body;
      };
      try {
        return reply(id, { content: [{ type: "text", text: text(tool.run(args)) }] });
      } catch (e) {
        return reply(id, { content: [{ type: "text", text: text(e.message) }], isError: true });
      }
    }
    default:
      // Notifications (`notifications/initialized`, ...) get no answer.
      if (request) fail(id, -32601, `No method ${method}`);
  }
}

createInterface({ input: process.stdin }).on("line", (line) => {
  if (!line.trim()) return;
  let message;
  try {
    message = JSON.parse(line);
  } catch {
    return fail(null, -32700, "Parse error");
  }
  try {
    handle(message);
  } catch (e) {
    process.stderr.write(`nsh-longbridge mcp: ${e.stack ?? e}\n`);
    if (message.id !== undefined) fail(message.id, -32603, String(e.message ?? e));
  }
});

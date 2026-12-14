// Writes `llms-full.txt` for the site's root (llmstxt.org): the agent
// skill's rules and every reference in one file, in the component index's
// order, with relative links made absolute. Run by `build-site.sh`; the
// references it joins are generated and checked by
// `cargo test --test skill`, and `llms.txt`, the index that links here, is
// kept in `website/public/`.
// Usage: node website/scripts/llms-full.mjs <out-file>   (Node 18 or Bun)

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const SKILL = "skills/nsh-longbridge";
const RAW = "https://raw.githubusercontent.com/longbridge/nsh-longbridge/main/";

const read = (path) => readFileSync(join(repo, path), "utf8");
const external = (target) => /^(https?:|mailto:)/.test(target);

/** `text` with each link target outside fenced code made absolute,
 * relative to `base`. */
function absolute(text, base) {
  let fence = false;
  return text
    .split("\n")
    .map((line) => {
      if (line.trimStart().startsWith("```")) fence = !fence;
      if (fence || line.trimStart().startsWith("```")) return line;
      return line.replace(/\]\(([^)]*)\)/g, (all, target) =>
        external(target) || target.startsWith("#") ? all : `](${RAW}${base}${target})`,
      );
    })
    .join("\n");
}

/** A generated reference without its generated-file comment. */
const body = (text) => text.replace(/^<!--[\s\S]*?-->\n/, "").trimStart();

const skill = read(`${SKILL}/SKILL.md`).replace(/^---\n[\s\S]*?\n---\n/, "").trimStart();
const index = read(`${SKILL}/references/components.md`);
const files = [
  "components.md",
  "theming.md",
  ...[...index.matchAll(/^\| \[`\w+`\]\(([\w-]+\.md)\)/gm)].map((m) => m[1]),
];

let out = `# nsh-longbridge\n\n${absolute(skill, `${SKILL}/`)}`;
if (!out.endsWith("\n")) out += "\n";
for (const file of files) {
  let text = absolute(body(read(`${SKILL}/references/${file}`)), `${SKILL}/references/`);
  if (!text.endsWith("\n")) text += "\n";
  out += `\n---\n\n${text}`;
}

const target = process.argv[2];
if (!target) {
  process.stderr.write("usage: node website/scripts/llms-full.mjs <out-file>\n");
  process.exit(2);
}
writeFileSync(target, out);

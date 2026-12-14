// The Agent skill page: what the library's skill gives a coding agent, a few
// things to ask for once it is in, the command that installs it (one per
// package manager), where its files land, what it covers, the MCP server
// (one setup per client, and its tools) and where to read more. Everything is
// the site's chrome; the tabs and the copy button are the library's.

import { cleanup, Clipboard, openUrl, Scroll, signal, Text, View, type JSX } from "nsh";
import { Button, Tabs, TabsList, TabsTrigger } from "nsh-longbridge";
import { ArrowRight, ArrowUpRight } from "nsh-icon-lucide";
import { componentPages } from "../catalog";
import { navigate } from "../router";
import { Code } from "../ui/code";
import { Glyph } from "../ui/icons";
import { Page, Section } from "../ui/layout";
import { columnWidth, contentWidth, narrow, tiny } from "../ui/screen";
import { REPOSITORY, site } from "../ui/site";
import { cardStyle, focusRing, ink } from "../ui/site-ui";

const SKILL_SOURCE = `${REPOSITORY}/tree/main/skills/nsh-longbridge`;
const SKILLS_SITE = "https://skills.sh";

interface Setup {
  id: string;
  text: string;
  json?: boolean;
  hint?: string;
}

/** The install command for each package manager. */
const managers: Setup[] = [
  { id: "npx", text: "npx skills add longbridge/nsh-longbridge" },
  { id: "pnpm", text: "pnpm dlx skills add longbridge/nsh-longbridge" },
  { id: "bun", text: "bunx skills add longbridge/nsh-longbridge" },
];

const mcpArgs = ["-y", "github:longbridge/nsh-longbridge"];
const server = `npx ${mcpArgs.join(" ")}`;

const clients: Setup[] = [
  {
    id: "Claude Code",
    text: `claude mcp add nsh-longbridge -- ${server}`,
    hint: "Run this in your app's folder. Claude Code adds the server for you in this project only. Choose JSON to share it with your team.",
  },
  {
    id: "Codex",
    text: `codex mcp add nsh-longbridge -- ${server}`,
    hint: "Codex adds the server to your user configuration (~/.codex/config.toml) for all projects.",
  },
  {
    id: "JSON",
    text: JSON.stringify({ mcpServers: { "nsh-longbridge": { command: "npx", args: mcpArgs } } }, null, 2),
    json: true,
    hint: "Use .mcp.json in the project root for Claude Code or .cursor/mcp.json for Cursor. If the file exists, merge the entry into mcpServers.",
  },
];

const tools = [
  { name: "list_components", does: "Lists the components, their parts and what each is for." },
  { name: "search_components", does: "Finds components by name or task and suggests alternatives." },
  { name: "get_component", does: "Returns props, events, parts and examples. Set full to true for the complete spec." },
  { name: "get_tokens", does: "Shows a component's tokens, a preset theme or the theming guide." },
  { name: "get_rules", does: "Returns the skill's rules for building and testing screens." },
  { name: "check_usage", does: "Checks TSX, Rust or theme JSON against the specs. Reports unknown names by line, suggests fixes and flags what it could not check." },
  { name: "add_to_project", does: "Previews dependency edits to nsh.json or Cargo.toml. Set apply to true to write them." },
  { name: "create_theme", does: "Checks token names and value types and returns theme JSON for your app." },
];

/** Things to ask for, and the components the skill steers each to. */
const prompts = [
  { text: "Add a settings screen with a name field and a weekly digest switch.", uses: "Field, Input, Switch" },
  { text: "Build an invoices table I can sort and select from.", uses: "DataTable" },
  { text: "Ask before deleting a project, and offer Undo after archiving one.", uses: "AlertDialog, Toast" },
  { text: "Restyle the app with a larger radius and the green preset.", uses: "The theme file" },
];

/** What the skill covers, from its own sections. */
const covers: { title: string; body: () => JSX.Element }[] = [
  {
    title: "Sets the library up",
    body: () => (
      <>
        It recognizes an app that uses the library, in TSX, Rust or both, and adds it when you ask:{" "}
        <Mono>nsh add github:longbridge/nsh-longbridge</Mono>.
      </>
    ),
  },
  {
    title: "Makes it the app's ui layer",
    body: () => (
      <>
        A library component wherever one fits, instead of a new control written over <Mono>nsh/base</Mono>. The app's
        own <Mono>src/ui/</Mono> keeps its compositions and domain pieces.
      </>
    ),
  },
  {
    title: "Picks the right component",
    body: () => (
      <>
        Forms as Fields. Select, Combobox or RadioGroup for one value from a set. AlertDialog for a question, Dialog for
        a form, a toast with Undo for what can be undone. Table or DataTable by the rows.
      </>
    ),
  },
  {
    title: "Themes through tokens",
    body: () => (
      <>
        The app's theme file for the whole app, a ThemeScope for a region, <Mono>class</Mono> and <Mono>style</Mono>{" "}
        for one instance. No copied components, no raw colors.
      </>
    ),
  },
  {
    title: "Tests what it builds",
    body: () => (
      <>Every overlay and control a feature adds is pressed by its label in a test, then checked in light and dark.</>
    ),
  },
  {
    title: "Looks names up",
    body: () => (
      <>
        One reference per component, generated from the specs: usage, props, events, parts, examples. Agents look a
        name up there instead of guessing it.
      </>
    ),
  },
];

function Mono(props: { children: string }) {
  return (
    <Text class="font-mono" style={{ color: site().ink, fontSize: 12.5 }}>
      {props.children}
    </Text>
  );
}

/** Two columns where they fit, one on phones. */
const columns = (gap: number) => {
  const w = contentWidth();
  return columnWidth(w, w >= 600 ? 2 : 1, gap);
};

function Prompts() {
  const s = () => site();
  return (
    <View class="flex-row flex-wrap gap-4">
      {prompts.map((p) => (
        <View class="gap-3 px-5 py-4" style={{ ...cardStyle(), borderRadius: 14, width: columns(16) }}>
          <View class="flex-row gap-3">
            <Text class="font-mono" style={{ color: s().citrus, fontSize: 13, lineHeight: 23 }}>
              ›
            </Text>
            <Text class="flex-1" style={{ color: s().ink, fontSize: 15, lineHeight: 23, letterSpacing: -0.1 }}>
              {p.text}
            </Text>
          </View>
          <Text class="font-mono" style={{ color: s().faint, fontSize: 11.5, marginLeft: 20 }}>
            {p.uses}
          </Text>
        </View>
      ))}
    </View>
  );
}

/** Each tab owns its scroll view so a new command starts at its first character. */
function SetupCard(props: { options: Setup[]; label: string; copyLabel: string }) {
  const selected = signal(props.options[0]);
  const copied = signal(false);
  let timer: number | undefined;
  cleanup(() => clearTimeout(timer));

  const copy = async () => {
    const option = selected();
    const result = await Clipboard.writeText(option.text);
    if (selected() !== option) return;
    clearTimeout(timer);
    copied.set(result !== "failed");
    timer = setTimeout(() => copied.set(false), 1600);
  };

  return (
    <View class="gap-3">
      <View class="overflow-hidden" style={cardStyle()}>
        <View class="h-[49px] flex-row items-center justify-between gap-2 pl-3 pr-2" style={{ borderBottomWidth: 1, borderColor: site().line }}>
          <Tabs
            value={selected().id}
            onChange={(e) => {
              selected.set(props.options.find((option) => option.id === e.value)!);
              copied.set(false);
            }}
          >
            <TabsList size="xs" accessibilityLabel={props.label}>
              {props.options.map((option) => (
                <TabsTrigger value={option.id}>
                  <Text>{option.id}</Text>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <Button
            size="xs"
            variant="outline"
            iconOnly={tiny()}
            icon={copied() ? "check" : "copy"}
            accessibilityLabel={copied() ? "Copied" : props.copyLabel}
            onPress={copy}
          >
            <Text>{copied() ? "Copied" : "Copy"}</Text>
          </Button>
        </View>
        {props.options.map((option) => (
          <If when={selected().id === option.id}>
            <Scroll horizontal style={{ backgroundColor: site().code.bg }} contentClass={`flex-row items-start gap-3 py-4 ${narrow() ? "px-4" : "px-5"}`}>
              <If when={!option.json}>
                <Text class="font-mono" style={{ color: site().citrus, fontSize: narrow() ? 12 : 13, lineHeight: 21 }}>
                  $
                </Text>
              </If>
              <Code text={option.text} size={narrow() ? 12 : 13} numbers={false} />
            </Scroll>
          </If>
        ))}
      </View>
      <If when={selected().hint}>
        <Text style={{ color: site().muted, fontSize: 14.5, lineHeight: 23 }}>{selected().hint!}</Text>
      </If>
    </View>
  );
}

function Install() {
  const s = () => site();
  return (
    <View class="gap-5">
      <SetupCard options={managers} label="Package manager" copyLabel="Copy the command" />
      <View class="gap-2">
        <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
          Add <Mono>-g</Mono> to install it for every project on your machine instead of this one.
        </Text>
        <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
          Skills are folders of instructions that coding agents load when a task needs them.{" "}
          <Text
            class={`rounded-sm ${focusRing}`}
            style={{ color: s().citrus, fontWeight: "550", cursor: "pointer" }}
            hoverStyle={{ textDecorationLine: "underline" }}
            role="link"
            onPress={() => openUrl(SKILLS_SITE)}
          >
            More on skills.sh
          </Text>
        </Text>
      </View>
    </View>
  );
}

function Mcp() {
  return (
    <View class="gap-5">
      <SetupCard options={clients} label="MCP setup" copyLabel="Copy the MCP setup" />
      <Text style={{ color: site().muted, fontSize: 14.5, lineHeight: 23 }}>
        To use the docs for your app's version, append <Mono>#&lt;commit&gt;</Mono> to <Mono>github:longbridge/nsh-longbridge</Mono>.
        Replace <Mono>&lt;commit&gt;</Mono> with the library revision in <Mono>nsh.lock</Mono> or <Mono>Cargo.lock</Mono>.
      </Text>
      <View class="gap-3">
        {tools.map((tool) => (
          <View class="gap-1">
            <Mono>{tool.name}</Mono>
            <Text style={{ color: site().muted, fontSize: 14.5, lineHeight: 23 }}>{tool.does}</Text>
          </View>
        ))}
      </View>
    </View>
  );
}

/** One place the skill lands: its path and what it is. */
function Path(props: { path: string; children?: JSX.Element }) {
  return (
    <View class="gap-1">
      <Text class="font-mono" style={{ color: site().ink, fontSize: 13, lineHeight: 20 }}>
        {props.path}
      </Text>
      <Text style={{ color: site().muted, fontSize: 13.5, lineHeight: 21 }}>{props.children}</Text>
    </View>
  );
}

function Where() {
  const s = () => site();
  const side = () => contentWidth() >= 600;
  const Row = (props: { label: string; command: string; last?: boolean; children?: JSX.Element }) => (
    <View
      class={side() ? "flex-row gap-6 px-5 py-5" : "gap-4 px-5 py-5"}
      style={{ borderBottomWidth: props.last ? 0 : 1, borderColor: s().line }}
    >
      <View class="gap-1" style={side() ? { width: 168 } : undefined}>
        <Text style={{ color: s().ink, fontSize: 14, fontWeight: "600" }}>{props.label}</Text>
        <Text class="font-mono" style={{ color: s().faint, fontSize: 11.5 }}>
          {props.command}
        </Text>
      </View>
      <View class="flex-1 min-w-0 gap-4">{props.children}</View>
    </View>
  );
  return (
    <View class="gap-5">
      <View class="overflow-hidden" style={cardStyle()}>
        <Row label="This project" command="skills add">
          <Path path=".agents/skills/nsh-longbridge/">
            SKILL.md and its references/. Agents that read .agents/skills (Codex, Cursor and others) use it there.
          </Path>
          <Path path=".claude/skills/nsh-longbridge">A link to it, for Claude Code.</Path>
          <Path path="skills-lock.json">
            The version installed. Commit it, and <Mono>npx skills install</Mono> restores the skill.
          </Path>
        </Row>
        <Row label="Every project" command="skills add -g" last>
          <Path path="~/.agents/skills/nsh-longbridge/">SKILL.md and its references/.</Path>
          <Path path="~/.claude/skills/nsh-longbridge">A link to it, for Claude Code.</Path>
        </Row>
      </View>
      <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
        <Mono>npx skills update</Mono> brings it up to date with the library.
      </Text>
    </View>
  );
}

function Covers() {
  const s = () => site();
  return (
    <View class="flex-row flex-wrap" style={{ columnGap: 32, rowGap: 28 }}>
      {covers.map((c) => (
        <View class="gap-1.5" style={{ width: columns(32) }}>
          <View class="flex-row items-center gap-2">
            <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: s().citrusFill }} />
            <Text style={{ color: s().ink, fontSize: 15, fontWeight: "600", letterSpacing: -0.2 }}>{c.title}</Text>
          </View>
          <Text style={{ color: s().muted, fontSize: 14, lineHeight: 22, marginLeft: 14 }}>{c.body()}</Text>
        </View>
      ))}
    </View>
  );
}

/** A way on: a card with a name, a line and an arrow (up and out when it leaves the site). */
function Link(props: { title: string; line: string; external?: boolean; onPress: () => void }) {
  const s = () => site();
  return (
    <View
      class={`gap-1 ${focusRing}`}
      style={{ width: columns(16), paddingHorizontal: 16, paddingVertical: 14, borderRadius: 12, borderWidth: 1, borderColor: s().border, cursor: "pointer" }}
      hoverStyle={{ backgroundColor: s().hover }}
      role="link"
      accessibilityLabel={props.title}
      onPress={props.onPress}
    >
      <View class="flex-row items-center gap-1.5">
        <Text style={{ color: s().ink, fontSize: 14.5, fontWeight: "550", letterSpacing: -0.1 }}>{props.title}</Text>
        <Glyph icon={props.external ? ArrowUpRight : ArrowRight} size={14} class={ink(s().muted)} />
      </View>
      <Text style={{ color: s().muted, fontSize: 13, lineHeight: 19 }}>{props.line}</Text>
    </View>
  );
}

export function SkillPage() {
  return (
    <Page
      eyebrow="Overview"
      title="Agent skill"
      description="Coding agents building an NSH app with this library get its skill, which works alongside NSH's own skill: which component to use, how to compose, theme and test them."
    >
      <Section title="What to ask for" description="Once the skill is in, describe the screen you want. The agent picks the components, puts them together and tests them.">
        <Prompts />
      </Section>
      <Section title="Install" description="Run it in your app's folder.">
        <Install />
      </Section>
      <Section title="Where it goes" description="The skill is a folder of Markdown: SKILL.md, and a reference per component.">
        <Where />
      </Section>
      <Section title="What it covers" description="What the skill tells an agent, in short.">
        <Covers />
      </Section>
      <Section title="MCP server" description="Give your agent the component references and tools to check code, add the library and create themes. Choose one setup. You need Node.js 18 or later with npx. No clone required.">
        <Mcp />
      </Section>
      <Section title="Learn more">
        <View class="flex-row flex-wrap gap-4">
          <Link title="The skill on GitHub" line="SKILL.md and its references, as installed." external onPress={() => openUrl(SKILL_SOURCE)} />
          <Link title="Components" line="Every component, with its variants, states and tokens." onPress={() => navigate(componentPages[0].id)} />
          <Link title="Theme studio" line="Make the theme file your agent's app will read." onPress={() => navigate("customize")} />
          <Link title="skills.sh" line="Skills for coding agents, and the skills command." external onPress={() => openUrl(SKILLS_SITE)} />
        </View>
      </Section>
    </Page>
  );
}

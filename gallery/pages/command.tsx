// The Command page: a palette on the page, its rows with icons, a ⌘K
// palette in a dialog, results the app finds itself, a checked choice,
// sizes, the empty list.

import { keymap, signal, Text, View } from "nsh";
import { Button, Command, CommandDialog, type CommandItem, Kbd, type Size, ThemeScope } from "nsh-longbridge";
import { Calendar, FileText, Glyph, Search, Star } from "../ui/icons";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const commands: CommandItem[] = [
  { id: "calendar", label: "Calendar", group: "Suggestions", keywords: ["date", "events"] },
  { id: "emoji", label: "Search Emoji", group: "Suggestions" },
  { id: "calculator", label: "Calculator", group: "Suggestions", disabled: true },
  { id: "profile", label: "Profile", group: "Settings", keywords: ["account", "user"], shortcut: "mod+p" },
  { id: "billing", label: "Billing", group: "Settings", keywords: ["plan", "invoice"], shortcut: "mod+b" },
  { id: "settings", label: "Settings", group: "Settings", keywords: ["preferences"], shortcut: "mod+s" },
];

const icons: Record<string, string> = {
  calendar: Calendar,
  emoji: Star,
  calculator: FileText,
  profile: Star,
  billing: FileText,
  settings: Search,
};

const pages = [
  "Getting started", "Installation", "Theming", "Tokens", "Dark mode", "Button", "Card", "Combobox", "Command",
  "Data table", "Date picker", "Dialog", "Dropdown menu", "Field", "Input", "Popover", "Select", "Slider", "Table",
  "Tabs", "Toast", "Tooltip",
];

export function CommandPage() {
  return (
    <Page
      eyebrow="Components"
      title="Command"
      description="A command palette: a search field over the app's commands in groups. Typing filters them by label and keywords; Arrow keys move the highlight, Enter runs it, Escape clears the query. Each command can show its shortcut."
    >
      <Demo hero>
        <View class="w-full max-w-[450px]">
          <Command items={commands} placeholder="Type a command or search…" accessibilityLabel="Commands" />
        </View>
      </Demo>

      <Section
        title="A ⌘K palette"
        description="CommandDialog holds a Command in a dialog near the window's top, with the field focused. The app opens it from its shortcut or a button; choosing a command closes it, and Escape clears the query, then closes it."
      >
        <Demo>
          <PaletteDemo />
        </Demo>
      </Section>

      <Section
        title="Icons and choices"
        description="renderItem draws a row's content (an icon and the label); the library still draws the row, its shortcut and the check of a checked item."
      >
        <Demos>
          <Demo label="With icons">
            <View class="w-full max-w-[360px]">
              <Command
                items={commands}
                placeholder="Search commands"
                accessibilityLabel="Commands with icons"
                renderItem={(entry) => (
                  <View class="flex-row items-center gap-2">
                    <Glyph icon={icons[entry.id] ?? Star} />
                    <Text class="min-w-0 flex-1 truncate">{entry.label}</Text>
                  </View>
                )}
              />
            </View>
          </Demo>
          <Demo label="A checked choice">
            <ThemeDemo />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="Results the app finds"
        description="filterable={false} leaves the filtering to the app: it hears each query (onQueryChange), sets the items it found and shows a spinner meanwhile (loading)."
      >
        <Demo>
          <SearchDemo />
        </Demo>
      </Section>

      <Section title="Sizes" description="size sets the rows' height, text and icons, and the search bar's, as a dropdown menu's rows.">
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <View class="w-full max-w-[360px]">
                <Command
                  size={size}
                  items={commands.slice(3)}
                  placeholder="Search settings"
                  accessibilityLabel={`Settings, ${size}`}
                />
              </View>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section title="Empty" description="While no command matches, the list shows its empty words, or the app's empty.">
        <Demos>
          <Demo label="No match">
            <View class="w-full max-w-[320px]">
              <Command items={commands} defaultQuery="xyz" accessibilityLabel="No match" />
            </View>
          </Demo>
          <Demo label="The app's words">
            <View class="w-full max-w-[320px]">
              <Command items={[]} empty={<Text>No recent files.</Text>} placeholder="Open a recent file" accessibilityLabel="Recent files" />
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section
        title="A phone app's rows"
        description="A host's theme draws a line between the rows (menu-item-separator) and a larger check (menu-item-check-size-*); the defaults draw neither."
      >
        <Demo>
          <View class="w-full max-w-[360px]">
            <ThemeScope tokens={{ "menu-item-separator": "var(--border)", "menu-item-check-size-md": "20px" }}>
              <Command
                items={[...commands.slice(3), { id: "dark", label: "Dark theme", checked: true }]}
                placeholder="Search settings"
                accessibilityLabel="Settings, a phone's rows"
              />
            </ThemeScope>
          </View>
        </Demo>
      </Section>

      <TokensSection prefix="command" component="Command" note="The rows read the menu's tokens and the surface the popover's; these are the command's own." />
    </Page>
  );
}

function PaletteDemo() {
  const open = signal(false);
  const ran = signal("");
  keymap.bind("mod+k", () => open.set(true));
  return (
    <View class="items-center gap-3">
      <Button variant="outline" onPress={() => open.set(true)}>
        <Glyph icon={Search} />
        <Text>Search…</Text>
        <Kbd>{keymap.label("mod+k")}</Kbd>
      </Button>
      <Text class="text-xs text-muted-foreground">{ran() ? `Ran: ${ran()}` : `Press ${keymap.label("mod+k")} or the button.`}</Text>
      <CommandDialog open={open()} onOpenChange={({ open: next }) => open.set(next)}>
        <Command items={commands} placeholder="Type a command or search…" onSelect={({ id }) => ran.set(id)} />
      </CommandDialog>
    </View>
  );
}

function ThemeDemo() {
  const theme = signal("system");
  const themes = () =>
    [
      { id: "light", label: "Light" },
      { id: "dark", label: "Dark" },
      { id: "system", label: "System" },
    ].map((t) => ({ id: t.id, label: t.label, group: "Theme", checked: t.id === theme() }));
  return (
    <View class="w-full max-w-[300px]">
      <Command items={themes()} searchable={false} accessibilityLabel="Theme" onSelect={({ id }) => theme.set(id)} />
    </View>
  );
}

function SearchDemo() {
  const query = signal("");
  const found = signal<CommandItem[]>([]);
  const loading = signal(false);
  let pending: ReturnType<typeof setTimeout> | undefined;
  const search = (q: string) => {
    query.set(q);
    if (pending) clearTimeout(pending);
    if (!q.trim()) {
      found.set([]);
      loading.set(false);
      return;
    }
    loading.set(true);
    // A server's answer, a moment later.
    pending = setTimeout(() => {
      const words = q.trim().toLowerCase();
      found.set(
        pages
          .filter((p) => p.toLowerCase().includes(words))
          .map((p) => ({ id: p, label: p, group: "Pages" })),
      );
      loading.set(false);
    }, 600);
  };
  return (
    <View class="w-full max-w-[420px]">
      <Command
        items={found()}
        filterable={false}
        loading={loading()}
        query={query()}
        onQueryChange={({ query }) => search(query)}
        placeholder="Search the docs"
        empty={<Text>{query().trim() ? "No pages match." : "Type to search the docs."}</Text>}
        accessibilityLabel="Docs"
      />
    </View>
  );
}

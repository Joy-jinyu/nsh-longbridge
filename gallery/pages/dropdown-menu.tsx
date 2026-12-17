// The DropdownMenu page: an account menu in an app's header, a view menu of
// checkbox and radio items, rows of free content with descriptions, a file's
// overflow menu, sizes and sides.

import { keymap, signal, Text, View } from "nsh";
import {
  Badge,
  Button,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  type Placement,
  type Size,
  ThemeScope,
} from "nsh-longbridge";
import { Bookmark, FileText, Glyph, Star } from "../ui/icons";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { narrow } from "../ui/screen";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];
const sides: Placement[] = ["bottom", "top", "right", "left"];

const files = [
  { name: "Q3 roadmap.pdf", note: "2.4 MB · Edited 2 hours ago" },
  { name: "Brand guidelines.fig", note: "18 MB · Edited yesterday" },
  { name: "Customer interviews.docx", note: "640 KB · Edited last week" },
];
const folders = ["Design", "Planning", "Archive"];

export function DropdownMenuPage() {
  // The hero's menu shows while its scene is in the window.
  const heroShown = signal(true);
  return (
    <Page
      eyebrow="Components"
      title="Dropdown Menu"
      description="Commands and settings a button opens: items with icons and shortcuts, checkbox and radio items, labels, separators and submenus. A popup at the trigger with a pointer, a sheet at the bottom of a phone."
    >
      <Demo hero class="items-stretch justify-start" inView={heroShown.set}>
        <AppHeader shown={heroShown()} />
      </Demo>

      <Section
        title="Checkbox and radio items"
        description="A checkbox item asks for the other value, a radio item for its own; the app sets them, and the menu stays open while it does."
      >
        <ViewMenuDemo />
      </Section>

      <Section
        title="Icons on checkable items"
        description="Radio and checkbox items take an icon at their start, as any item; the check sits at their end. The submenu has a width of its own."
      >
        <SpeedMenuDemo />
      </Section>

      <Section
        title="Free content and descriptions"
        description="A row's children go in their order: an icon of the app's own set or a logo before the label takes the leading icon's place and color, a badge or a shortcut sits at the end. A description goes under the label."
      >
        <RowsDemo />
      </Section>

      <Section
        title="An overflow menu"
        description="An icon-only button opens a row's actions. A submenu opens beside its item (a page of the sheet on a phone); a destructive item turns red when highlighted."
      >
        <Demo class="items-stretch">
          <View class="w-full max-w-[560px] self-center">
            {files.map((f, i) => (
              <FileRow name={f.name} note={f.note} last={i === files.length - 1} />
            ))}
          </View>
        </Demo>
      </Section>

      <Section
        title="Sizes"
        description="The size is set on the menu: its rows' height and text, as a Button of that size. Touch screens get 44 point rows whatever it is."
      >
        <Demo row>
          {sizes.map((size) => (
            <DropdownMenu
              size={size}
              trigger={
                <Button variant="outline" size={size} iconEnd="chevron-down">
                  <Text>{size}</Text>
                </Button>
              }
            >
              <DropdownMenuItem icon="settings">
                <Text>Settings</Text>
              </DropdownMenuItem>
              <DropdownMenuItem icon="activity">
                <Text>Activity</Text>
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem icon="log-out">
                <Text>Log out</Text>
              </DropdownMenuItem>
            </DropdownMenu>
          ))}
        </Demo>
      </Section>

      <Section
        title="Sides"
        description="The placement and align props put the menu on a side of its trigger; it goes to the other side when only that one has room, and slides in from it."
      >
        <Demo row class="gap-6 py-16">
          {sides.map((side) => (
            <DropdownMenu
              placement={side}
              align="start"
              trigger={
                <Button variant="outline">
                  <Text>{side[0].toUpperCase() + side.slice(1)}</Text>
                </Button>
              }
            >
              <DropdownMenuItem>
                <Text>Copy link</Text>
              </DropdownMenuItem>
              <DropdownMenuItem>
                <Text>Share</Text>
              </DropdownMenuItem>
            </DropdownMenu>
          ))}
        </Demo>
      </Section>

      <Section
        title="A phone app's rows"
        description="A host's theme gives the rows a line between them (menu-item-separator), a larger check (menu-item-check-size-*), medium text (menu-item-font-weight) and a dimmed press (menu-item-active-opacity); the defaults draw none of it."
      >
        <Demo>
          <ThemeScope
            tokens={{
              "menu-item-separator": "var(--border)",
              "menu-item-check-size-md": "20px",
              "menu-item-font-weight": 500,
              "menu-item-active-opacity": 0.7,
            }}
          >
            <DropdownMenu
              trigger={
                <Button variant="outline">
                  <Text>Sort by</Text>
                </Button>
              }
            >
              <DropdownMenuCheckboxItem checked>
                <Text>Name</Text>
              </DropdownMenuCheckboxItem>
              <DropdownMenuCheckboxItem checked={false}>
                <Text>Date modified</Text>
              </DropdownMenuCheckboxItem>
              <DropdownMenuItem icon="user">
                <Text>Mine first</Text>
              </DropdownMenuItem>
            </DropdownMenu>
          </ThemeScope>
        </Demo>
      </Section>

      <TokensSection
        prefix="menu"
        component="DropdownMenu"
        note="Select's list shares these tokens, so a change here reaches it too. The popup's fill, edge, corners and shadow are the popover tokens. menu-item-icon-visible and menu-group-separator-visible are a host's conventions: 0 draws no leading icons and no lines between groups, as menus on web pages."
      />
    </Page>
  );
}

/**
 * An app's header: the workspace, its navigation and the account menu at the
 * end, held open as the page opens (it closes as any menu does, and shows
 * only while `shown`: the scene in the window) in a frame tall enough for it.
 */
function AppHeader(props: { shown: boolean }) {
  const last = signal("");
  const open = signal(true);
  return (
    <View class="w-full min-h-[400px] justify-between">
      <View class="flex-row items-center gap-4 rounded-xl border border-border bg-background px-4 py-3">
        <View class="flex-row items-center gap-2">
          <View class="size-7 items-center justify-center rounded-md bg-primary">
            <Text class="text-xs font-semibold text-primary-foreground">A</Text>
          </View>
          <Text class="text-sm font-semibold text-foreground">Acme Inc</Text>
        </View>
        {/* On a phone the navigation would crowd the account menu out. */}
        <View class="flex-1 flex-row items-center gap-1">
          {narrow() ? null : (
            <>
              <Button variant="ghost" size="sm">
                <Text>Overview</Text>
              </Button>
              <Button variant="ghost" size="sm">
                <Text>Deployments</Text>
              </Button>
            </>
          )}
        </View>
        <AccountMenu open={open() && props.shown} onOpenChange={(o) => open.set(o)} onSelect={(what) => last.set(what)} />
      </View>
      <Text class="text-xs text-muted-foreground">{last() === "" ? "Choose an item: the menu reports it and closes." : `Chose: ${last()}`}</Text>
    </View>
  );
}

function AccountMenu(props: { open: boolean; onOpenChange: (open: boolean) => void; onSelect: (what: string) => void }) {
  return (
    <DropdownMenu
      open={props.open}
      onOpenChange={(e) => props.onOpenChange(e.open)}
      align="end"
      contentClass="w-56"
      trigger={
        <Button variant="outline" size="sm" iconEnd="chevron-down">
          <Text>Sofia Davis</Text>
        </Button>
      }
    >
      <DropdownMenuLabel>
        <Text>My Account</Text>
      </DropdownMenuLabel>
      <DropdownMenuGroup>
        <DropdownMenuItem onSelect={() => props.onSelect("Profile")}>
          <Text>Profile</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("shift+mod+p")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => props.onSelect("Billing")}>
          <Text>Billing</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+b")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => props.onSelect("Settings")}>
          <Text>Settings</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+,")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
      </DropdownMenuGroup>
      <DropdownMenuSeparator />
      <DropdownMenuGroup>
        <DropdownMenuItem onSelect={() => props.onSelect("Team")}>
          <Text>Team</Text>
        </DropdownMenuItem>
        <DropdownMenuSub
          trigger={
            <DropdownMenuSubTrigger>
              <Text>Invite users</Text>
            </DropdownMenuSubTrigger>
          }
        >
          <DropdownMenuItem onSelect={() => props.onSelect("Invite by email")}>
            <Text>Email</Text>
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => props.onSelect("Invite by message")}>
            <Text>Message</Text>
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onSelect={() => props.onSelect("Invite link")}>
            <Text>Copy invite link</Text>
          </DropdownMenuItem>
        </DropdownMenuSub>
        <DropdownMenuItem onSelect={() => props.onSelect("New team")}>
          <Text>New Team</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+t")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
      </DropdownMenuGroup>
      <DropdownMenuSeparator />
      <DropdownMenuItem onSelect={() => props.onSelect("Support")}>
        <Text>Support</Text>
      </DropdownMenuItem>
      <DropdownMenuItem disabled>
        <Text>API</Text>
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem onSelect={() => props.onSelect("Log out")}>
        <Text>Log out</Text>
        <DropdownMenuShortcut>
          <Text>{keymap.label("shift+mod+q")}</Text>
        </DropdownMenuShortcut>
      </DropdownMenuItem>
    </DropdownMenu>
  );
}

/** An editor's View menu: panels shown (checkbox items) and the panel's side (radio items). */
function ViewMenuDemo() {
  const statusBar = signal(true);
  const activityBar = signal(false);
  const minimap = signal(true);
  const position = signal("bottom");
  const shown = () =>
    [statusBar() && "status bar", activityBar() && "activity bar", minimap() && "minimap"].filter((s) => s).join(", ") ||
    "nothing";
  return (
    <Demo row label={`Shown: ${shown()} · panel at the ${position()}`}>
      <DropdownMenu
        contentClass="w-56"
        trigger={
          <Button variant="outline" iconEnd="chevron-down">
            <Text>View</Text>
          </Button>
        }
      >
        <DropdownMenuLabel>
          <Text>Appearance</Text>
        </DropdownMenuLabel>
        <DropdownMenuCheckboxItem checked={statusBar()} onChange={(e) => statusBar.set(e.checked)}>
          <Text>Status Bar</Text>
        </DropdownMenuCheckboxItem>
        <DropdownMenuCheckboxItem checked={activityBar()} onChange={(e) => activityBar.set(e.checked)}>
          <Text>Activity Bar</Text>
        </DropdownMenuCheckboxItem>
        <DropdownMenuCheckboxItem checked={minimap()} onChange={(e) => minimap.set(e.checked)}>
          <Text>Minimap</Text>
        </DropdownMenuCheckboxItem>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>
          <Text>Panel Position</Text>
        </DropdownMenuLabel>
        <DropdownMenuRadioGroup value={position()} onChange={(e) => position.set(e.value)}>
          <DropdownMenuRadioItem value="top">
            <Text>Top</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="bottom">
            <Text>Bottom</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="right">
            <Text>Right</Text>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
      </DropdownMenu>
    </Demo>
  );
}

/** Rows of free content: an app's icons before the labels, a shortcut and a badge at the end; radio items with descriptions. */
function RowsDemo() {
  const plan = signal("team");
  return (
    <Demo row label={`Plan: ${plan()}`}>
      <DropdownMenu
        contentClass="w-64"
        trigger={
          <Button variant="outline" iconEnd="chevron-down">
            <Text>Document</Text>
          </Button>
        }
      >
        <DropdownMenuItem>
          <Glyph icon={FileText} />
          <Text>Open as text</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+o")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Glyph icon={Bookmark} />
          <Text>Bookmark</Text>
          <Badge variant="secondary">
            <Text>New</Text>
          </Badge>
        </DropdownMenuItem>
        <DropdownMenuItem description="Shown first on the home page">
          <Glyph icon={Star} />
          <Text>Feature</Text>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>
          <Text>Plan</Text>
        </DropdownMenuLabel>
        <DropdownMenuRadioGroup value={plan()} onChange={(e) => plan.set(e.value)}>
          <DropdownMenuRadioItem value="personal" description="One person, every feature">
            <Text>Personal</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="team" description="Shared spaces and roles">
            <Text>Team</Text>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
      </DropdownMenu>
    </Demo>
  );
}

/** A choice of one, with icons at the rows' start and the checks at their end; a wider submenu. */
function SpeedMenuDemo() {
  const speed = signal("balanced");
  const stream = signal(true);
  return (
    <Demo row label={`Speed: ${speed()} · streaming ${stream() ? "on" : "off"}`}>
      <DropdownMenu
        contentClass="w-56"
        trigger={
          <Button variant="outline" iconEnd="chevron-down">
            <Text>Speed</Text>
          </Button>
        }
      >
        <DropdownMenuRadioGroup value={speed()} onChange={(e) => speed.set(e.value)}>
          <DropdownMenuRadioItem icon="activity" value="fast">
            <Text>Fast</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem icon="layout-dashboard" value="balanced">
            <Text>Balanced</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem icon="search" value="thorough">
            <Text>Thorough</Text>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuCheckboxItem icon="download" checked={stream()} onChange={(e) => stream.set(e.checked)}>
          <Text>Streaming</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+shift+s")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuCheckboxItem>
        <DropdownMenuSub
          contentClass="w-64"
          trigger={
            <DropdownMenuSubTrigger icon="settings">
              <Text>More options</Text>
            </DropdownMenuSubTrigger>
          }
        >
          <DropdownMenuItem>
            <Text>Reset to the defaults</Text>
          </DropdownMenuItem>
          <DropdownMenuItem>
            <Text>Open the settings</Text>
          </DropdownMenuItem>
        </DropdownMenuSub>
      </DropdownMenu>
    </Demo>
  );
}

/** A file in a list, its actions in an overflow menu. */
function FileRow(props: { name: string; note: string; last: boolean }) {
  const moved = signal<string | null>(null);
  return (
    <View class={`flex-row items-center gap-3 py-3 ${props.last ? "" : "border-b border-border"}`}>
      <View class="flex-1 gap-0.5">
        <Text class="truncate text-sm font-medium text-foreground">{props.name}</Text>
        <Text class="text-xs text-muted-foreground">{props.note}</Text>
      </View>
      <If when={moved()}>
        <Badge variant="secondary">
          <Text>{moved()!}</Text>
        </Badge>
      </If>
      <DropdownMenu
        align="end"
        trigger={<Button variant="ghost" size="sm" iconOnly icon="ellipsis" accessibilityLabel={`Actions for ${props.name}`} />}
      >
        <DropdownMenuItem inset>
          <Text>Rename</Text>
        </DropdownMenuItem>
        <DropdownMenuItem inset>
          <Text>Duplicate</Text>
          <DropdownMenuShortcut>
            <Text>{keymap.label("mod+d")}</Text>
          </DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuSub
          trigger={
            <DropdownMenuSubTrigger icon="arrow-right">
              <Text>Move to</Text>
            </DropdownMenuSubTrigger>
          }
        >
          {folders.map((folder) => (
            <DropdownMenuItem onSelect={() => moved.set(folder)}>
              <Text>{folder}</Text>
            </DropdownMenuItem>
          ))}
        </DropdownMenuSub>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" icon="trash-2">
          <Text>Delete</Text>
        </DropdownMenuItem>
      </DropdownMenu>
    </View>
  );
}

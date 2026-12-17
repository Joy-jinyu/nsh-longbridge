// The Sheet page: an edit form's panel in place, sheets to open at each
// edge (a form at the right, navigation at the left, a search at the top,
// actions at the bottom), one without the "×", controlled; a phone's bottom
// sheet (rounded, a grabber, swiped closed, a row of equal buttons).

import { Scroll, type Signal, signal, Text, View } from "nsh";
import {
  Button,
  Input,
  type InputRef,
  Label,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  Switch,
  ThemeScope,
  toast,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

export function SheetPage() {
  return (
    <Page
      eyebrow="Components"
      title="Sheet"
      description="A panel that slides in from an edge of the window over a dimmed page: navigation, filters, a row's details or its edit form. The focus and screen readers stay inside until it closes, then the focus goes back."
    >
      <Demo hero class="items-end overflow-hidden bg-muted/40 p-0">
        <ProfilePanel />
      </Demo>

      <Section
        title="Each edge"
        description="side is right by default, or left, top or bottom. Escape, the overlay, the × and a SheetClose close it."
      >
        <Demo row class="gap-3">
          <EditProfileSheet />
          <NavigationSheet />
          <SearchSheet />
          <ActionsSheet />
        </Demo>
      </Section>

      <Section
        title="A long body"
        description="The body between the header and the footer is the app's: a Scroll with flex-auto keeps the header at the top and the footer at the bottom."
      >
        <Demo row class="gap-3">
          <SettingsSheet />
        </Demo>
      </Section>

      <Section
        title="A phone's bottom sheet"
        description="grabber and closeOnSwipe: a bar at the top, and a swipe down closes it. A theme gives the rest: sheet-radius rounds the corners away from the edge (0 and 20 here), sheet-footer-layout 2 puts the buttons in one row of equal widths (sheet-footer-gap 12), sheet-close-icon-size and sheet-close-foreground restyle the ×, and sheet-float-max-width makes it float, centered, on a tablet."
      >
        <Demo row class="gap-3">
          <PickSheet label="Square" radius={0} />
          <PickSheet label="Rounded" radius={20} />
        </Demo>
      </Section>

      <Section title="Controlled" description="The app owns open. onOpen comes once the sheet is all there: the place to focus its first field.">
        <ControlledDemo />
      </Section>

      <TokensSection prefix="sheet" component="Sheet" />
    </Page>
  );
}

/** The fields of a profile: a name and a username, each named by its label. */
function ProfileFields(props: { name?: Signal<InputRef | undefined> }) {
  const name = props.name ?? signal<InputRef>();
  const username = signal<InputRef>();
  return (
    <View class="gap-4 px-4">
      <View class="gap-2">
        <Label htmlFor={name()}>
          <Text>Name</Text>
        </Label>
        <Input ref={name} defaultValue="Pedro Duarte" />
      </View>
      <View class="gap-2">
        <Label htmlFor={username()}>
          <Text>Username</Text>
        </Label>
        <Input ref={username} defaultValue="@peduarte" />
      </View>
    </View>
  );
}

/** The panel drawn in place: the look of an open sheet at the right. */
function ProfilePanel() {
  return (
    <SheetContent class="h-[420px]">
      <ProfileBody />
    </SheetContent>
  );
}

function ProfileBody() {
  return (
    <>
      <SheetHeader>
        <SheetTitle>
          <Text>Edit profile</Text>
        </SheetTitle>
        <SheetDescription>
          <Text>Make changes to your profile here. Click save when you're done.</Text>
        </SheetDescription>
      </SheetHeader>
      <ProfileFields />
      <SheetFooter>
        <SheetClose variant="default" onPress={() => toast("Profile saved", { kind: "success" })}>
          <Text>Save changes</Text>
        </SheetClose>
        <SheetClose>
          <Text>Close</Text>
        </SheetClose>
      </SheetFooter>
    </>
  );
}

function EditProfileSheet() {
  return (
    <Sheet trigger={<Button variant="outline"><Text>Right</Text></Button>}>
      <SheetContent>
        <ProfileBody />
      </SheetContent>
    </Sheet>
  );
}

const places = ["Inbox", "Drafts", "Sent", "Archive", "Trash"];

/** Navigation from the left: its rows run to the panel's edges. */
function NavigationSheet() {
  const current = signal("Inbox");
  return (
    <Sheet trigger={<Button variant="outline"><Text>Left</Text></Button>}>
      <SheetContent side="left">
        <SheetHeader>
          <SheetTitle>
            <Text>Mail</Text>
          </SheetTitle>
        </SheetHeader>
        <View class="gap-1 px-2">
          {places.map((place) => (
            <SheetClose
              variant={current() === place ? "secondary" : "ghost"}
              class="justify-start"
              onPress={() => current.set(place)}
            >
              <Text>{place}</Text>
            </SheetClose>
          ))}
        </View>
      </SheetContent>
    </Sheet>
  );
}

/** A search at the top: a band as tall as its content. */
function SearchSheet() {
  return (
    <Sheet trigger={<Button variant="outline"><Text>Top</Text></Button>}>
      <SheetContent side="top">
        <SheetHeader>
          <SheetTitle>
            <Text>Search</Text>
          </SheetTitle>
          <SheetDescription>
            <Text>Find a page, a person or a file.</Text>
          </SheetDescription>
        </SheetHeader>
        <View class="px-4 pb-4">
          <Input placeholder="Type to search…" accessibilityLabel="Search" />
        </View>
      </SheetContent>
    </Sheet>
  );
}

/** Actions at the bottom, without the "×": its buttons close it. */
function ActionsSheet() {
  return (
    <Sheet trigger={<Button variant="outline"><Text>Bottom</Text></Button>}>
      <SheetContent side="bottom" showCloseButton={false}>
        <SheetHeader>
          <SheetTitle>
            <Text>Share this page</Text>
          </SheetTitle>
          <SheetDescription>
            <Text>Anyone who has the link will be able to view it.</Text>
          </SheetDescription>
        </SheetHeader>
        <SheetFooter class="pt-0">
          <SheetClose variant="default" onPress={() => toast("Link copied")}>
            <Text>Copy link</Text>
          </SheetClose>
          <SheetClose>
            <Text>Cancel</Text>
          </SheetClose>
        </SheetFooter>
      </SheetContent>
    </Sheet>
  );
}

const accounts = ["Main account", "Savings", "Joint account"];

/** A list to pick from at the bottom, in a phone host's look with `radius` corners. */
function PickSheet(props: { label: string; radius: number }) {
  const picked = signal(accounts[0]);
  return (
    <ThemeScope
      tokens={{
        "sheet-radius": `${props.radius}px`,
        "sheet-footer-layout": 2,
        "sheet-footer-gap": "12px",
        "sheet-close-icon-size": "20px",
        "sheet-close-foreground": "var(--muted-foreground)",
        "sheet-close-opacity": 1,
        "sheet-float-max-width": "560px",
      }}
    >
      <Sheet closeOnSwipe trigger={<Button variant="outline"><Text>{props.label}</Text></Button>}>
        <SheetContent side="bottom" grabber>
          <SheetHeader>
            <SheetTitle>
              <Text>Choose an account</Text>
            </SheetTitle>
          </SheetHeader>
          <View class="px-4">
            {accounts.map((name) => (
              <Button variant={picked() === name ? "secondary" : "ghost"} class="justify-start" onPress={() => picked.set(name)}>
                <Text>{name}</Text>
              </Button>
            ))}
          </View>
          <SheetFooter>
            <SheetClose>
              <Text>Cancel</Text>
            </SheetClose>
            <SheetClose variant="default" onPress={() => toast(`${picked()} chosen`)}>
              <Text>Confirm</Text>
            </SheetClose>
          </SheetFooter>
        </SheetContent>
      </Sheet>
    </ThemeScope>
  );
}

const settings = [
  ["Email notifications", "Get a message for every reply."],
  ["Push notifications", "On this device only."],
  ["Weekly digest", "A summary every Monday."],
  ["Mentions only", "Ignore the rest of a thread."],
  ["Sounds", "Play a sound for new messages."],
  ["Badges", "Count unread messages on the icon."],
  ["Previews", "Show the first line of a message."],
  ["Read receipts", "Let others know when you read."],
];

function SettingsSheet() {
  // Controlled switches: each row's value, kept here.
  const on = settings.map((_, i) => signal(i % 3 !== 2));
  return (
    <Sheet trigger={<Button variant="outline"><Text>Notification settings</Text></Button>}>
      <SheetContent>
        <SheetHeader>
          <SheetTitle>
            <Text>Notifications</Text>
          </SheetTitle>
          <SheetDescription>
            <Text>Choose what reaches you, and how.</Text>
          </SheetDescription>
        </SheetHeader>
        <Scroll class="flex-auto" contentClass="gap-5 px-4">
          {settings.map(([title, detail], i) => (
            <View class="flex-row items-center gap-3">
              <View class="flex-1 gap-1">
                <Text class="text-sm font-medium">{title}</Text>
                <Text class="text-sm text-muted-foreground">{detail}</Text>
              </View>
              <Switch
                checked={on[i]()}
                onChange={({ checked }) => on[i].set(checked)}
                accessibilityLabel={title}
              />
            </View>
          ))}
        </Scroll>
        <SheetFooter>
          <SheetClose variant="default">
            <Text>Done</Text>
          </SheetClose>
        </SheetFooter>
      </SheetContent>
    </Sheet>
  );
}

function ControlledDemo() {
  const open = signal(false);
  const log = signal<string[]>([]);
  const first = signal<InputRef>();
  const note = (entry: string) => log.set([...log().slice(-3), entry]);
  return (
    <Demos>
      <Demo row label={`open: ${open()}`}>
        <Button onPress={() => open.set(true)}>
          <Text>Open from the app</Text>
        </Button>
        <Sheet
          open={open()}
          onOpenChange={(e) => {
            open.set(e.open);
            note(`openChange: ${e.open} (${e.reason})`);
          }}
          onOpen={() => {
            first()?.focus();
            note("open");
          }}
          onClose={() => note("close")}
        >
          <SheetContent>
            <SheetHeader>
              <SheetTitle>
                <Text>Edit profile</Text>
              </SheetTitle>
              <SheetDescription>
                <Text>The name field has the focus as it opens.</Text>
              </SheetDescription>
            </SheetHeader>
            <ProfileFields name={first} />
            <SheetFooter>
              <SheetClose variant="default">
                <Text>Save changes</Text>
              </SheetClose>
              <SheetClose>
                <Text>Cancel</Text>
              </SheetClose>
            </SheetFooter>
          </SheetContent>
        </Sheet>
      </Demo>
      <Demo label="Its events, newest last" class="items-start justify-start">
        {log().length === 0 ? (
          <Text class="text-sm text-muted-foreground">Nothing yet</Text>
        ) : (
          log().map((l) => <Text class="font-mono text-xs text-foreground">{l}</Text>)
        )}
      </Demo>
    </Demos>
  );
}

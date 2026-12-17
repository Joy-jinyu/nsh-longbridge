// The Toast page: an event created with Undo, the kinds, a loading toast
// replaced by its result, the answer of each button, the remaining-time
// bar (an undo, a retry), where the stack is.

import { signal, Text, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  dismissToast,
  RadioGroup,
  RadioGroupItem,
  toast,
  type ToastKind,
} from "nsh-longbridge";
import { numberOf, resetTokens, setToken } from "../theme";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";
import { toasterTimer } from "../ui/toaster";

const kinds: { kind: ToastKind; label: string; title: string; description?: string }[] = [
  { kind: "default", label: "Default", title: "Event has been created", description: "Sunday, December 03, 2023 at 9:00 AM" },
  { kind: "success", label: "Success", title: "Changes saved" },
  { kind: "info", label: "Info", title: "Be at the area 10 minutes before the event time" },
  { kind: "warning", label: "Warning", title: "Event start time cannot be earlier than 8am" },
  { kind: "error", label: "Error", title: "Event has not been created", description: "Check your connection and try again." },
  { kind: "loading", label: "Loading", title: "Syncing your calendar…" },
];

// `toast-placement`'s values, in their numbers' order.
const placements = ["Top left", "Top center", "Top right", "Bottom left", "Bottom center", "Bottom right"];

// `toast-close-button-visible`'s values, in their numbers' order.
const closeButtons = ["No ×", "A ×", "A × on hover"];

// A phone app's toast: as wide as its words, at the top center, dropping in.
const phoneLook: Record<string, string> = {
  "toast-placement": "1",
  "toast-fit": "1",
  "toast-min-width": "120px",
  "toast-max-width": "320px",
  "toast-padding-x": "20px",
  "toast-padding-y": "12px",
  "toast-title-font-weight": "600",
  "toast-motion": "1",
  "toast-align": "1",
};

export function ToastPage() {
  return (
    <Page
      eyebrow="Components"
      title="Toast"
      description="Brief messages at a corner of the window that stack and go by themselves. Place one Toaster at the app's root; call toast() from anywhere."
    >
      <Demo hero label="Add it to the calendar: the toast shows at the corner of the window, with Undo.">
        <EventCard />
      </Demo>

      <Section title="Kinds" description="The kind sets the icon before the text, nothing else. A loading toast spins and never times out. The pointer on the stack spreads it out and pauses the time.">
        <Demo row>
          {kinds.map((k) => (
            <Button
              variant="outline"
              onPress={() => toast(k.title, { kind: k.kind, description: k.description, id: k.kind === "loading" ? "sync" : undefined })}
            >
              <Text>{k.label}</Text>
            </Button>
          ))}
          <Button variant="ghost" onPress={() => dismissToast()}>
            <Text>Dismiss all</Text>
          </Button>
        </Demo>
      </Section>

      <Section title="Answers and changes" description="A toast() call resolves once the toast is gone, with the button that closed it. A toast shown again with its id changes in place: a loading toast becomes its result.">
        <Demos>
          <AnswerDemo />
          <UploadDemo />
        </Demos>
      </Section>

      <Section title="Remaining time" description="A toast with a button shows how long the button stays: a thin bar along its edge that runs out with its time. The pointer on the stack stops it; a toast changed in place starts it over. With reduced motion there is none.">
        <Demos>
          <UndoDemo />
          <RetryDemo />
        </Demos>
        <TimerDemo />
      </Section>

      <Section title="Where the stack is" description="Where the stack is and whether toasts show the × are the host's: the toast-placement and toast-close-button-visible tokens, which these change in the gallery's theme. On touch screens and windows narrower than 600 the stack spans the window at that edge. Toasts show above an open dialog.">
        <PlacementDemo />
      </Section>

      <Section title="A phone app's toast" description="Its tokens give a host its own toast: toast-fit makes it as wide as its words, between toast-min-width and toast-max-width; toast-padding-x and toast-padding-y, toast-title-font-weight and toast-align change its box; toast-motion 1 drops it in from above on a spring.">
        <LookDemo />
      </Section>

      <TokensSection prefix="toast" component="Toast" />
    </Page>
  );
}

/** A calendar event, created with an Undo. */
function EventCard() {
  const created = signal(false);
  const create = async () => {
    created.set(true);
    const { action } = await toast("Event has been created", {
      description: "Sunday, December 03, 2023 at 9:00 AM",
      action: { id: "undo", label: "Undo" },
    });
    if (action === "undo") created.set(false);
  };
  return (
    <Card class="w-full max-w-[360px]">
      <CardHeader>
        <CardTitle>
          <Text>Team sync</Text>
        </CardTitle>
        <CardDescription>
          <Text>Sunday, December 03 · 9:00 – 9:30 AM</Text>
        </CardDescription>
      </CardHeader>
      <CardContent class="gap-3">
        <View class="flex-row items-center gap-2">
          <Badge variant={created() ? "default" : "outline"}>
            <Text>{created() ? "On your calendar" : "Not added"}</Text>
          </Badge>
        </View>
        <Text class="text-sm text-muted-foreground">Weekly planning with the design and platform teams.</Text>
      </CardContent>
      <CardFooter>
        <Button class="flex-1" disabled={created()} onPress={create}>
          <Text>Add to calendar</Text>
        </Button>
      </CardFooter>
    </Card>
  );
}

function AnswerDemo() {
  const answer = signal("—");
  const ask = async () => {
    answer.set("waiting…");
    const { action } = await toast("Message archived", {
      description: "It is out of your inbox.",
      cancel: { id: "open", label: "Open" },
      action: { id: "undo", label: "Undo" },
      duration: 8000,
    });
    answer.set(action ?? "null (it went by itself, a swipe or ×)");
  };
  return (
    <Demo row label={`answer: ${answer()}`}>
      <Button variant="outline" onPress={ask}>
        <Text>Archive</Text>
      </Button>
    </Demo>
  );
}

function UploadDemo() {
  const busy = signal(false);
  const upload = (fails: boolean) => {
    busy.set(true);
    toast("Uploading report.pdf…", { id: "upload", kind: "loading" });
    setTimeout(async () => {
      busy.set(false);
      if (fails) {
        // It stays until answered, so it gives its own way out: no "×" shows under the default tokens.
        const { action } = await toast("Upload failed", { id: "upload", kind: "error", description: "Check your connection.", duration: Infinity, action: { id: "retry", label: "Retry" } });
        if (action === "retry") upload(false);
      } else {
        toast("Uploaded report.pdf", { id: "upload", kind: "success" });
      }
    }, 2000);
  };
  return (
    <Demo row label="One toast, changed in place">
      <Button variant="outline" disabled={busy()} onPress={() => upload(false)}>
        <Text>Upload</Text>
      </Button>
      <Button variant="outline" disabled={busy()} onPress={() => upload(true)}>
        <Text>Upload, failing</Text>
      </Button>
    </Demo>
  );
}

/** A project deleted with Undo: the bar is the window to take it back. */
function UndoDemo() {
  const projects = signal(3);
  const remove = async () => {
    projects.set(projects() - 1);
    const { action } = await toast("Project deleted", {
      description: "“Website redesign” and its 12 tasks.",
      action: { id: "undo", label: "Undo" },
      duration: 6000,
    });
    if (action === "undo") projects.set(projects() + 1);
  };
  return (
    <Demo row label={`An undo: ${projects()} projects`}>
      <Button variant="outline" disabled={projects() === 0} onPress={remove}>
        <Text>Delete project</Text>
      </Button>
      <Button variant="ghost" disabled={projects() === 3} onPress={() => projects.set(3)}>
        <Text>Reset</Text>
      </Button>
    </Demo>
  );
}

/** A message that failed to send, with Retry; a retry changes the same toast. */
function RetryDemo() {
  const state = signal("—");
  const send = async (): Promise<void> => {
    state.set("failed");
    const { action } = await toast("Message not sent", {
      id: "send",
      kind: "error",
      description: "The connection dropped.",
      action: { id: "retry", label: "Retry" },
      duration: 8000,
    });
    if (action !== "retry") return;
    state.set("sending…");
    toast("Sending…", { id: "send", kind: "loading" });
    setTimeout(() => {
      state.set("sent");
      toast("Message sent", { id: "send", kind: "success" });
    }, 1500);
  };
  return (
    <Demo row label={`A retry: ${state()}`}>
      <Button variant="outline" onPress={send}>
        <Text>Send, failing</Text>
      </Button>
    </Demo>
  );
}

const timers: { id: string; label: string; value: boolean | undefined }[] = [
  { id: "auto", label: "On toasts with a button", value: undefined },
  { id: "on", label: "On every toast that times out", value: true },
  { id: "off", label: "Off", value: false },
];

/** The `Toaster`'s `timer`. */
function TimerDemo() {
  return (
    <Demo class="items-stretch" label="The Toaster's timer; a toast's own timer wins">
      <View class="flex-row flex-wrap items-start gap-x-12 gap-y-6 self-center">
        <RadioGroup
          accessibilityLabel="Remaining-time bar"
          value={timers.find((t) => t.value === toasterTimer())?.id ?? "auto"}
          onChange={(e) => toasterTimer.set(timers.find((t) => t.id === e.value)?.value)}
          class="gap-3"
        >
          {timers.map((t) => (
            <RadioGroupItem value={t.id}>
              <Text>{t.label}</Text>
            </RadioGroupItem>
          ))}
        </RadioGroup>
        <View class="gap-3">
          <Button variant="outline" onPress={() => toast("Link copied", { duration: 6000 })}>
            <Text>Without a button</Text>
          </Button>
          <Button variant="outline" onPress={() => toast("Moved to Archive", { action: { id: "undo", label: "Undo" }, duration: 6000 })}>
            <Text>With Undo</Text>
          </Button>
        </View>
      </View>
    </Demo>
  );
}

function PlacementDemo() {
  return (
    <Demo class="items-stretch">
      <View class="flex-row flex-wrap items-start gap-x-12 gap-y-6 self-center">
        <RadioGroup
          accessibilityLabel="Placement"
          value={String(numberOf("toast-placement"))}
          onChange={(e) => {
            setToken("theme", "toast-placement", e.value);
            toast(`Shown ${placements[Number(e.value)].toLowerCase()}`);
          }}
          class="gap-3"
        >
          {placements.map((label, i) => (
            <RadioGroupItem value={String(i)}>
              <Text>{label}</Text>
            </RadioGroupItem>
          ))}
        </RadioGroup>
        <View class="gap-4">
          <RadioGroup
            accessibilityLabel="Close button"
            value={String(numberOf("toast-close-button-visible"))}
            onChange={(e) => setToken("theme", "toast-close-button-visible", e.value)}
            class="gap-3"
          >
            {closeButtons.map((label, i) => (
              <RadioGroupItem value={String(i)}>
                <Text>{label}</Text>
              </RadioGroupItem>
            ))}
          </RadioGroup>
          <Button variant="outline" onPress={() => toast("Here", { description: "Where the host's tokens put it." })}>
            <Text>Show a toast</Text>
          </Button>
        </View>
      </View>
    </Demo>
  );
}

function LookDemo() {
  const names = Object.keys(phoneLook);
  return (
    <Demo row>
      <RadioGroup
        accessibilityLabel="Toast look"
        value={numberOf("toast-motion") === 1 ? "phone" : "default"}
        onChange={(e) => {
          resetTokens(names);
          if (e.value === "phone") for (const name of names) setToken("theme", name, phoneLook[name]);
          toast("Copied", { description: "The link is on the clipboard." });
        }}
        class="gap-3"
      >
        <RadioGroupItem value="default">
          <Text>This library's</Text>
        </RadioGroupItem>
        <RadioGroupItem value="phone">
          <Text>A phone app's</Text>
        </RadioGroupItem>
      </RadioGroup>
    </Demo>
  );
}

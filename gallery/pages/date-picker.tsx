// The DatePicker page: a meeting scheduled with a date and a time and a
// report's period, sizes beside fields, states, ranges and presets, a
// dashboard's period applied with Apply, dates and times, the app's own
// trigger, in a dialog.

import { signal, Text, View } from "nsh";
import {
  Button,
  DatePicker,
  Dialog,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  type DatePickerValue,
  type DateRangePreset,
  Input,
  Label,
  Select,
  type SelectItem,
  type Size,
  ThemeScope,
} from "nsh-longbridge";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const rooms: SelectItem[] = [
  { value: "atlas", title: "Atlas (8 seats)" },
  { value: "harbor", title: "Harbor (4 seats)" },
  { value: "summit", title: "Summit (12 seats)" },
];

/** `YYYY-MM-DD` of a date's local fields. */
function isoDate(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** The ISO date `n` days after `iso`. */
function addDays(iso: string, n: number): string {
  const [y, m, d] = iso.split("-").map(Number);
  return isoDate(new Date(y, m - 1, d + n));
}

/** The first and last ISO dates of the month `n` months from `iso`'s. */
function monthOf(iso: string, n: number): [string, string] {
  const [y, m] = iso.split("-").map(Number);
  return [isoDate(new Date(y, m - 1 + n, 1)), isoDate(new Date(y, m + n, 0))];
}

const states: { label: string; note: string; value?: string; invalid?: boolean; disabled?: boolean }[] = [
  { label: "Start date", note: "Placeholder" },
  { label: "Due date", note: "With a value", value: "2026-12-15" },
  { label: "Delivery", note: "Invalid", invalid: true },
  { label: "Signed on", note: "Disabled", value: "2026-10-02", disabled: true },
];

export function DatePickerPage() {
  return (
    <Page
      eyebrow="Components"
      title="Date Picker"
      description="A date, a range of dates or a date and time, picked from a calendar that a field opens: a popup at the field on desktops, a sheet at the bottom on touch screens. Presets set the value in one press; a time row edits the time."
    >
      <Demo hero>
        <MeetingForm />
      </Demo>

      <Section
        title="Sizes"
        description="The field is an Input of the same size, so a date picker, a select, a field and a button line up; the calendar's cells take the size too."
      >
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <DatePicker class="w-48" size={size} defaultValue="2026-11-26" accessibilityLabel={`Date, ${size}`} />
              <View class="flex-1 min-w-32 max-w-48">
                <Input size={size} placeholder="Title" accessibilityLabel={`Title, ${size}`} />
              </View>
              <Button size={size}>
                <Text>Save</Text>
              </Button>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section
        title="States"
        description="Without a value the text and the icon are muted. Invalid turns the edge and the ring destructive; disabled dims it and it does not open. Open, the field keeps its focus edge."
      >
        <Demo class="items-stretch">
          <View class="w-full flex-row flex-wrap gap-x-6 gap-y-6">
            {states.map((s) => (
              <View class="flex-1 min-w-44 gap-2">
                <Label disabled={s.disabled}>
                  <Text>{s.label}</Text>
                </Label>
                <DatePicker
                  class="w-full"
                  defaultValue={s.value}
                  invalid={s.invalid}
                  disabled={s.disabled}
                  accessibilityLabel={s.label}
                />
                <Text class={`text-xs ${s.invalid ? "text-destructive" : "text-muted-foreground"}`}>
                  {s.invalid ? "Pick a delivery day." : s.note}
                </Text>
              </View>
            ))}
          </View>
        </Demo>
      </Section>

      <Section
        title="Ranges and presets"
        description="With range the first press starts the range and the second ends it and closes the popup. Presets sit beside the calendar on desktops and above it in a sheet; past days are out of reach here."
      >
        <PeriodDemo />
      </Section>

      <Section
        title="Apply to commit"
        description="confirm keeps the choice pending until Apply: a pick or a preset fills the calendar and the typed fields, and the popup stays open; Cancel, Escape or a press outside drop it. Each preset shows the dates it stands for. Type a date in the field's format or as 2026-10-28; what does not read turns the field red when you leave it. On a touch screen the sheet ends with the pending value and Cancel / Apply."
      >
        <Demos>
          <AnalyticsDemo />
          <Demo label="confirm with timePrecision: the time row, then Apply">
            <DatePicker
              class="w-64"
              confirm
              timePrecision="minute"
              defaultValue="2026-11-26T14:30"
              accessibilityLabel="Publish at"
            />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="A date and a time"
        description="timePrecision adds a time row under the calendar: type the digits, or move with the arrows. On desktops the popup stays open for the time and Done under it (or a press on the picked day) closes it. The hours follow the user's settings unless hourCycle sets them."
      >
        <Demos>
          <Demo label={'hourCycle="h12"'}>
            <DatePicker
              class="w-64"
              timePrecision="minute"
              hourCycle="h12"
              defaultValue="2026-11-26T14:30"
              accessibilityLabel="Reminder"
            />
          </Demo>
          <Demo label={'hourCycle="h23", seconds, dateFormat="%Y-%m-%d"'}>
            <DatePicker
              class="w-64"
              timePrecision="second"
              hourCycle="h23"
              dateFormat="%Y-%m-%d"
              defaultValue="2026-11-26T09:05:30"
              accessibilityLabel="Log from"
            />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="The app's trigger"
        description="The trigger prop places the app's own element, here an icon button in a toolbar; it opens the popup and screen readers hear it as the date field."
      >
        <ToolbarDemo />
      </Section>

      <Section
        title="In a dialog"
        description="Opened in a dialog, the popup is drawn over it, with Apply too. Escape closes the popup first and gives the focus back to the field; the next Escape closes the dialog."
      >
        <Demos>
          <Demo label="A date">
            <Dialog trigger={<Button variant="outline"><Text>Move the deadline</Text></Button>}>
              <DialogContent class="max-w-sm">
                <DialogHeader>
                  <DialogTitle>
                    <Text>Move the deadline</Text>
                  </DialogTitle>
                </DialogHeader>
                <DatePicker class="w-full" defaultValue="2026-11-20" accessibilityLabel="Deadline in a dialog" />
                <DialogFooter>
                  <DialogClose>
                    <Text>Cancel</Text>
                  </DialogClose>
                  <DialogClose variant="default">
                    <Text>Move</Text>
                  </DialogClose>
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </Demo>
          <Demo label="A period, applied with Apply">
            <Dialog trigger={<Button variant="outline"><Text>Filter by period</Text></Button>}>
              <DialogContent class="max-w-sm">
                <DialogHeader>
                  <DialogTitle>
                    <Text>Filter by period</Text>
                  </DialogTitle>
                </DialogHeader>
                <DatePicker class="w-full" range confirm defaultValue={["2026-11-02", "2026-11-08"]} accessibilityLabel="Period in a dialog" />
                <DialogFooter>
                  <DialogClose>
                    <Text>Cancel</Text>
                  </DialogClose>
                  <DialogClose variant="default">
                    <Text>Filter</Text>
                  </DialogClose>
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </Demo>
        </Demos>
      </Section>

      <Section
        title="A phone app's sheet"
        description="A host whose pickers start their sheet with a title and a close button sets the menu-sheet tokens; menu-list-presentation 2 shows the sheet here on any device. The title is sheetTitle, else accessibilityLabel."
      >
        <Demos>
          <Demo label="Title, close button and grabber">
            <ThemeScope
              tokens={{
                "menu-list-presentation": 2,
                "menu-sheet-header-visible": 1,
                "menu-sheet-close-button-visible": 1,
                "menu-sheet-grabber-visible": 1,
                "menu-sheet-title-font-size": "24px",
                "menu-sheet-title-font-weight": 600,
              }}
            >
              <DatePicker class="w-48" defaultValue="2026-11-26" sheetTitle="Delivery date" accessibilityLabel="Delivery" />
            </ThemeScope>
          </Demo>
          <Demo label="With Apply">
            <ThemeScope
              tokens={{
                "menu-list-presentation": 2,
                "menu-sheet-header-visible": 1,
                "menu-sheet-close-button-visible": 1,
              }}
            >
              <DatePicker class="w-64" range confirm defaultValue={["2026-11-02", "2026-11-08"]} accessibilityLabel="Stay" />
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection
        prefix="date-picker"
        component="DatePicker"
        note="The field takes the Input tokens, the popup the Popover tokens and the calendar the Calendar tokens, shared with them."
      />
    </Page>
  );
}

/** A meeting: a title, a room, a start with its time. */
function MeetingForm() {
  const start = signal<DatePickerValue>("2026-12-03T10:00");
  const room = signal<string | null>("harbor");
  return (
    <View class="w-full max-w-[420px] gap-5">
      <View class="gap-1">
        <Text class="text-sm font-medium text-foreground">New meeting</Text>
        <Text class="text-sm text-muted-foreground">Everyone invited gets the time in their own zone.</Text>
      </View>
      <View class="gap-2">
        <Label>
          <Text>Title</Text>
        </Label>
        <Input defaultValue="Quarterly planning" accessibilityLabel="Title" />
      </View>
      <View class="flex-row flex-wrap gap-3">
        <View class="flex-1 min-w-52 gap-2">
          <Label>
            <Text>Starts</Text>
          </Label>
          <DatePicker
            class="w-full"
            timePrecision="minute"
            value={start()}
            onChange={(e) => start.set(e.value)}
            accessibilityLabel="Starts"
          />
        </View>
        <View class="flex-1 min-w-36 max-w-44 gap-2">
          <Label>
            <Text>Room</Text>
          </Label>
          <Select class="w-full" items={rooms} value={room()} onChange={(e) => room.set(e.value)} accessibilityLabel="Room" />
        </View>
      </View>
      <View class="flex-row justify-end gap-2 pt-1">
        <Button variant="ghost">
          <Text>Cancel</Text>
        </Button>
        <Button disabled={start() === null}>
          <Text>Send invites</Text>
        </Button>
      </View>
    </View>
  );
}

/** A report's period: two months, presets from today. */
function PeriodDemo() {
  const today = isoDate(new Date());
  const period = signal<DatePickerValue>([addDays(today, 7), addDays(today, 20)]);
  const presets: DateRangePreset[] = [
    { label: "Today", value: today },
    { label: "Next 7 days", value: [today, addDays(today, 6)] },
    { label: "Next 14 days", value: [today, addDays(today, 13)] },
    { label: "Next 30 days", value: [today, addDays(today, 29)] },
  ];
  return (
    <Demo label={`value: ${JSON.stringify(period())}`}>
      <DatePicker
        class="w-[300px]"
        range
        numberOfMonths={2}
        value={period()}
        onChange={(e) => period.set(e.value)}
        presets={presets}
        disabledMatcher={{ before: today }}
        accessibilityLabel="Report period"
      />
    </Demo>
  );
}

/** A dashboard's period: nothing reloads until Apply. */
function AnalyticsDemo() {
  const today = isoDate(new Date());
  const period = signal<DatePickerValue>([addDays(today, -29), today]);
  const reloads = signal(0);
  const presets: DateRangePreset[] = [
    { label: "Today", value: [today, today] },
    { label: "Last 7 days", value: [addDays(today, -6), today] },
    { label: "Last 30 days", value: [addDays(today, -29), today] },
    { label: "Last month", value: monthOf(today, -1) },
    { label: "This month", value: [monthOf(today, 0)[0], today] },
    { label: "Year to date", value: [`${today.slice(0, 4)}-01-01`, today] },
  ];
  return (
    <Demo label={`reloaded ${reloads()} time${reloads() === 1 ? "" : "s"}`}>
      <View class="w-full max-w-[560px] gap-4 rounded-xl border border-border bg-card p-5">
        <View class="flex-row items-start justify-between gap-4 flex-wrap">
          <View class="gap-1">
            <Text class="text-sm text-muted-foreground">Revenue</Text>
            <Text class="text-2xl font-semibold text-foreground">$48,210.00</Text>
          </View>
          <DatePicker
            class="w-[260px]"
            range
            confirm
            numberOfMonths={2}
            value={period()}
            onChange={(e) => {
              period.set(e.value);
              reloads.set(reloads() + 1);
            }}
            presets={presets}
            disabledMatcher={{ after: today }}
            accessibilityLabel="Report period"
          />
        </View>
        <Text class="text-xs text-muted-foreground">
          {Array.isArray(period()) ? `Showing ${(period() as string[]).join(" to ")}` : "No period"}
        </Text>
      </View>
    </Demo>
  );
}

/** A toolbar jumping to a date. */
function ToolbarDemo() {
  const day = signal<DatePickerValue>("2026-11-26");
  return (
    <Demo label={`showing: ${day() ?? "nothing"}`}>
      <View class="flex-row items-center gap-1 rounded-lg border border-border p-1">
        <Button variant="ghost" size="sm">
          <Text>Today</Text>
        </Button>
        <DatePicker
          value={day()}
          onChange={(e) => day.set(e.value)}
          accessibilityLabel="Jump to date"
          trigger={<Button variant="ghost" size="sm" iconOnly icon="calendar" accessibilityLabel="Jump to date" />}
        />
        <Text class="px-2 text-sm text-foreground">{typeof day() === "string" ? (day() as string) : ""}</Text>
      </View>
    </Demo>
  );
}

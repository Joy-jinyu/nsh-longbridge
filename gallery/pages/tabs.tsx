// The Tabs page: account settings in cards, the looks, sizes, icons and a
// disabled tab, folder tabs that close, a segmented filter that is a radio
// group, many tabs with a "More" menu, vertical, controlled.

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
  Input,
  Label,
  Switch,
  type Size,
  Tabs,
  TabsClose,
  TabsContent,
  TabsList,
  TabsTrigger,
  type TabsVariant,
} from "nsh-longbridge";
import { numberOf } from "../theme";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];
const variants: TabsVariant[] = ["default", "line", "outline"];
const ranges = ["Day", "Week", "Month", "Year"];
const files = ["Report.pdf", "Notes.md", "Budget.xlsx", "Roadmap.key"];
const statuses = ["All", "Open", "Closed"];
const issues = [
  { title: "Crash on launch", open: true },
  { title: "Typo in settings", open: false },
  { title: "Slow search", open: true },
];
const steps = [
  { value: "details", title: "Details", body: "Name the project and pick its region." },
  { value: "team", title: "Team", body: "Invite the people who deploy it." },
  { value: "deploy", title: "Deploy", body: "Connect a repository and ship the first build." },
];

export function TabsPage() {
  return (
    <Page
      eyebrow="Components"
      title="Tabs"
      description="Views of one page, one shown at a time: a list of triggers and a panel for each. A pill on a muted track, or a line under the chosen tab; horizontal or vertical."
    >
      <Demo hero>
        <AccountTabs />
      </Demo>

      <Section
        title="Variants"
        description={`The default look puts the chosen tab on a raised pill; variant="line" underlines it in a row and fills it in a column, for a page's sections; variant="outline" frames each tab as a pill, the chosen one's frame and text in the primary color.`}
      >
        <Demos>
          {variants.map((variant) => (
            <Demo label={variant}>
              <Tabs defaultValue="week">
                {/* Outline pills are framed and spaced, so a row of four at md outgrows a third of the page: shown at
                    sm, the size an outline tab bar is usually used at. */}
                <TabsList
                  variant={variant}
                  size={variant === "outline" ? "sm" : undefined}
                  accessibilityLabel={`Range, ${variant}`}
                >
                  {ranges.map((r) => (
                    <TabsTrigger value={r.toLowerCase()}>
                      <Text>{r}</Text>
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
            </Demo>
          ))}
        </Demos>
      </Section>

      <Section title="Sizes" description="The size is set on the list: its height, the triggers' text and padding, as a Button of that size.">
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <Tabs defaultValue="week">
                <TabsList size={size} accessibilityLabel={`Range, ${size}`}>
                  {ranges.map((r) => (
                    <TabsTrigger value={r.toLowerCase()}>
                      <Text>{r}</Text>
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
              <Button size={size} variant="outline">
                <Text>Export</Text>
              </Button>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section
        title="Icons and a disabled tab"
        description="A trigger's icon sits before its text. A disabled trigger is dimmed and the arrow keys pass over it."
      >
        <ProjectTabs />
      </Section>

      <Section
        title="Folder tabs that close"
        description={`variant="enclosed" joins the chosen tab to its panel. A TabsClose in a trigger makes it closable: its ×, the middle mouse button on the tab, or Delete and Backspace on the focused tab report onClose; the app removes the tab and picks the next one. Tab goes from the list to the panel.`}
      >
        <FilesDemo />
      </Section>

      <Section
        title="A segmented filter"
        description={`With role="radiogroup" the list is a radio group for screen readers: it sets what the page below shows rather than switching panels, and every arrow moves and selects.`}
      >
        <FilterDemo />
      </Section>

      <Section
        title="Many tabs"
        description={`With overflow="menu" the tabs that do not fit go to a "More" menu at the row's end, listed by their textValue; the selected one stays in the row. Left out, the host's convention decides (tabs-list-overflow, "visible" by default). Narrow the window to see the row give way.`}
      >
        <OverflowDemo />
        <OverflowDemo variant="outline" />
      </Section>

      <Section
        title="Vertical and controlled"
        description={`With orientation="vertical" the triggers stack beside the panels; the up and down arrows move between them. The app can own value, here with steps of a wizard.`}
      >
        <Demos>
          <SettingsDemo />
          <WizardDemo />
        </Demos>
      </Section>

      <Section
        title="Metric"
        description={`variant="metric": each tab a figure to compare, its label over its count, in equal framed columns; the selected one in the primary color with a bar under it. A count in the other variants follows the label, muted.`}
      >
        {/* A row of its own: the columns need the width a long label ("Resolved today") takes. */}
        <Demos>
          <Demo label="metric" class="items-stretch">
            <MetricDemo />
          </Demo>
        </Demos>
        <Demos>
          <Demo label="count on a segmented list">
            <Tabs defaultValue="all">
              <TabsList accessibilityLabel="Tickets">
                <TabsTrigger value="all" count="128">
                  <Text>All</Text>
                </TabsTrigger>
                <TabsTrigger value="review" count="12">
                  <Text>In review</Text>
                </TabsTrigger>
                <TabsTrigger value="approved" count="98">
                  <Text>Approved</Text>
                </TabsTrigger>
              </TabsList>
            </Tabs>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="tabs" component="Tabs" />
    </Page>
  );
}

/** Account and password cards, one tab each. */
function AccountTabs() {
  return (
    <Tabs defaultValue="account" class="w-full max-w-[400px] gap-3">
      <TabsList accessibilityLabel="Settings">
        <TabsTrigger value="account">
          <Text>Account</Text>
        </TabsTrigger>
        <TabsTrigger value="password">
          <Text>Password</Text>
        </TabsTrigger>
      </TabsList>
      <TabsContent value="account">
        <Card>
          <CardHeader>
            <CardTitle>
              <Text>Account</Text>
            </CardTitle>
            <CardDescription>
              <Text>Make changes to your account here. Click save when you're done.</Text>
            </CardDescription>
          </CardHeader>
          <CardContent class="gap-4">
            <View class="gap-2">
              <Label>
                <Text>Name</Text>
              </Label>
              <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
            </View>
            <View class="gap-2">
              <Label>
                <Text>Username</Text>
              </Label>
              <Input defaultValue="@peduarte" accessibilityLabel="Username" />
            </View>
          </CardContent>
          <CardFooter>
            <Button>
              <Text>Save changes</Text>
            </Button>
          </CardFooter>
        </Card>
      </TabsContent>
      <TabsContent value="password">
        <Card>
          <CardHeader>
            <CardTitle>
              <Text>Password</Text>
            </CardTitle>
            <CardDescription>
              <Text>Change your password here. After saving, you'll be logged out.</Text>
            </CardDescription>
          </CardHeader>
          <CardContent class="gap-4">
            <View class="gap-2">
              <Label>
                <Text>Current password</Text>
              </Label>
              <Input masked accessibilityLabel="Current password" />
            </View>
            <View class="gap-2">
              <Label>
                <Text>New password</Text>
              </Label>
              <Input masked accessibilityLabel="New password" />
            </View>
          </CardContent>
          <CardFooter>
            <Button>
              <Text>Save password</Text>
            </Button>
          </CardFooter>
        </Card>
      </TabsContent>
    </Tabs>
  );
}

/** A project's views, underlined, with icons; billing is not open to this member. */
function ProjectTabs() {
  return (
    <Demo class="items-stretch justify-start">
      <Tabs defaultValue="overview" class="w-full gap-4">
        <TabsList variant="line" accessibilityLabel="Project">
          <TabsTrigger value="overview" icon="layout-dashboard">
            <Text>Overview</Text>
          </TabsTrigger>
          <TabsTrigger value="activity" icon="activity">
            <Text>Activity</Text>
          </TabsTrigger>
          <TabsTrigger value="settings" icon="settings">
            <Text>Settings</Text>
          </TabsTrigger>
          <TabsTrigger value="billing" disabled>
            <Text>Billing</Text>
          </TabsTrigger>
        </TabsList>
        <TabsContent value="overview">
          <View class="gap-1">
            <Text class="text-2xl font-semibold tabular-nums text-foreground">99.98%</Text>
            <Text class="text-sm text-muted-foreground">Uptime over the last 30 days.</Text>
          </View>
        </TabsContent>
        <TabsContent value="activity">
          <View class="flex-row items-center gap-2">
            <Badge variant="secondary">
              <Text>Ready</Text>
            </Badge>
            <Text class="text-sm text-muted-foreground">Olivia deployed main 2 minutes ago.</Text>
          </View>
        </TabsContent>
        <TabsContent value="settings">
          <Text class="text-sm text-muted-foreground">Domains, environment variables and build settings.</Text>
        </TabsContent>
      </Tabs>
    </Demo>
  );
}

/** Open files in folder tabs: each closes, the next one taking its place. */
function FilesDemo() {
  const open = signal(files);
  const tab = signal<string | null>(files[0]);
  const close = (name: string) => {
    const list = open();
    const at = list.indexOf(name);
    const rest = list.filter((f) => f !== name);
    open.set(rest);
    if (tab() === name) tab.set(rest[Math.min(at, rest.length - 1)] ?? null);
  };
  return (
    <Demo label={`${open().length} open`} class="items-stretch justify-start">
      <Tabs value={tab()} onChange={(e) => tab.set(e.value)} class="w-full">
        <TabsList variant="enclosed" accessibilityLabel="Open files" class="w-full">
          {open().map((name) => (
            <TabsTrigger value={name} onClose={() => close(name)}>
              <Text>{name}</Text>
              <TabsClose accessibilityLabel={`Close ${name}`} />
            </TabsTrigger>
          ))}
        </TabsList>
        {open().map((name) => (
          <TabsContent value={name} class="border border-t-0 border-border p-4">
            <Text class="text-sm text-muted-foreground">{`The contents of ${name}.`}</Text>
          </TabsContent>
        ))}
      </Tabs>
      <View class="flex-row justify-end">
        <Button variant="outline" size="sm" disabled={open().length === files.length} onPress={() => { open.set(files); tab.set(files[0]); }}>
          <Text>Reopen all</Text>
        </Button>
      </View>
    </Demo>
  );
}

/** A filter over one list: a radio group, no panels. */
function FilterDemo() {
  const status = signal("all");
  const shown = () => issues.filter((i) => status() === "all" || i.open === (status() === "open"));
  return (
    <Demo label={`role="radiogroup"`} class="items-stretch justify-start">
      <Tabs value={status()} onChange={(e) => status.set(e.value)} class="gap-3">
        <TabsList role="radiogroup" accessibilityLabel="Status">
          {statuses.map((s) => (
            <TabsTrigger value={s.toLowerCase()}>
              <Text>{s}</Text>
            </TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
      <View class="gap-1">
        {shown().map((i) => (
          <Text class="text-sm text-foreground">{i.title}</Text>
        ))}
      </View>
    </Demo>
  );
}

const sections = ["Overview", "Analytics", "Reports", "Notifications", "Settings", "Billing", "Members", "Integrations"];

/** Eight tabs in a column narrower than they are: the rest in "More". */
function OverflowDemo(props: { variant?: TabsVariant }) {
  const tab = signal("overview");
  const variant = props.variant ?? "line";
  return (
    <Demo label={`overflow="menu" variant="${variant}"`} class="items-stretch justify-start">
      <View class="w-full max-w-md">
        <Tabs value={tab()} onChange={(e) => tab.set(e.value)}>
          <TabsList
            overflow="menu"
            variant={variant}
            accessibilityLabel={variant === "line" ? "Project sections" : `Sections, ${variant}`}
          >
            {sections.map((s) => (
              <TabsTrigger value={s.toLowerCase()} textValue={s}>
                {s}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
      </View>
      <Text class="text-sm text-muted-foreground">{`Selected: ${tab()}`}</Text>
    </Demo>
  );
}

/** Settings in a side column. */
function SettingsDemo() {
  return (
    <Demo label={`orientation="vertical" variant="line"`} class="items-stretch justify-start">
      <Tabs defaultValue="general" orientation="vertical" class="gap-6">
        <TabsList variant="line" accessibilityLabel="Settings sections">
          <TabsTrigger value="general">
            <Text>General</Text>
          </TabsTrigger>
          <TabsTrigger value="notifications">
            <Text>Notifications</Text>
          </TabsTrigger>
          <TabsTrigger value="security">
            <Text>Security</Text>
          </TabsTrigger>
        </TabsList>
        <TabsContent value="general" class="flex-1">
          <Setting label="Compact sidebar" />
        </TabsContent>
        <TabsContent value="notifications" class="flex-1">
          <Setting label="Email me about mentions" on />
        </TabsContent>
        <TabsContent value="security" class="flex-1">
          <Setting label="Two-factor authentication" on />
        </TabsContent>
      </Tabs>
    </Demo>
  );
}

/** A wizard: the app owns the tab, Back and Next move it. */
function WizardDemo() {
  const step = signal(0);
  return (
    <Demo label={`value: ${steps[step()].value}`} class="items-stretch justify-start">
      <Tabs value={steps[step()].value} onChange={(e) => step.set(steps.findIndex((s) => s.value === e.value))} class="gap-4">
        <TabsList variant="line" accessibilityLabel="Steps">
          {steps.map((s, i) => (
            <TabsTrigger value={s.value}>
              <Text>{`${i + 1}. ${s.title}`}</Text>
            </TabsTrigger>
          ))}
        </TabsList>
        {steps.map((s) => (
          <TabsContent value={s.value}>
            <Text class="text-sm text-muted-foreground">{s.body}</Text>
          </TabsContent>
        ))}
      </Tabs>
      <View class="flex-row justify-end gap-2">
        <Button variant="outline" size="sm" disabled={step() === 0} onPress={() => step.set(step() - 1)}>
          <Text>Back</Text>
        </Button>
        <Button size="sm" disabled={step() === steps.length - 1} onPress={() => step.set(step() + 1)}>
          <Text>Next</Text>
        </Button>
      </View>
    </Demo>
  );
}

/**
 * A switch that keeps its own state, on a row as tall as the list: centered on the first trigger beside it (the
 * list's padding is even, so its first trigger is centered in the list's height).
 */
function Setting(props: { label: string; on?: boolean }) {
  const on = signal(props.on ?? false);
  return (
    <View class={`justify-center h-[${numberOf("tabs-list-height-md")}px]`}>
      <Switch checked={on()} onChange={(e) => on.set(e.checked)}>
        <Text>{props.label}</Text>
      </Switch>
    </View>
  );
}

function MetricDemo() {
  const queue = signal("pending");
  const queues = [
    { value: "pending", label: "Pending", count: "128" },
    { value: "today", label: "Resolved today", count: "56" },
    { value: "overdue", label: "Overdue", count: "3" },
  ];
  return (
    <View class="w-full max-w-[560px] gap-3 self-center">
      <Tabs value={queue()} onChange={(e) => queue.set(e.value)}>
        <TabsList variant="metric" accessibilityLabel="Queues">
          {queues.map((q) => (
            <TabsTrigger value={q.value} count={q.count}>
              <Text>{q.label}</Text>
            </TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
      <Text class="text-sm text-muted-foreground">Showing: {queues.find((q) => q.value === queue())?.label}</Text>
    </View>
  );
}

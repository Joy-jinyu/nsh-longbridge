// The Components page: every component at a glance, by kind, as a card that
// opens its page. Each card holds a small preview drawn by the library
// itself on the theme's background, so a preset or a token edit restyles
// the whole index at once; under it, the component's name and its line
// (`ui/kinds.ts`). The cards' frames and words are the site's.
//
// Most previews work: their controls take the pointer and the keyboard on
// local state, with no way out of the card (a Select, a Combobox and a Date
// Picker open their popups over the page, as on their pages). There the
// card's foot is the link to the component's page, after the controls in
// the Tab order. A preview that changes stays inside its box: the box is as
// tall as every card's, and what opens in place (the accordion) has its own
// fixed height.
//
// The rest are pictures: the whole card takes the press and the keyboard
// focus, never what it shows, and the screen reader hears its name and line
// once. These are the components that only show something, and the layers a
// component opens (dialogs, sheets, menus, tooltips, toasts, hover cards),
// drawn in place with their own tokens, inside the card, rather than opened
// over the page. Loops stand still (but a spinner's and a shimmer's, which
// are what those two show).

import { signal, Text, View, type JSX } from "nsh";
import {
  Accordion,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
  Alert,
  AlertDescription,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertTitle,
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Button,
  ButtonGroup,
  ButtonGroupText,
  Calendar,
  Card,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Checkbox,
  Combobox,
  Command,
  DataTable,
  type DataTableSort,
  DatePicker,
  DescriptionDetails,
  DescriptionItem,
  DescriptionList,
  DescriptionTerm,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  Field,
  FieldDescription,
  FieldLabel,
  Icon,
  Input,
  InputGroup,
  InputGroupAddon,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
  Kbd,
  KbdGroup,
  Label,
  NumberInput,
  Pagination,
  Progress,
  RadioGroup,
  RadioGroupItem,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Select,
  SelectionBar,
  SelectionBarAction,
  SelectionBarSeparator,
  Separator,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  Shimmer,
  Skeleton,
  Slider,
  Spinner,
  Stepper,
  StepperItem,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Tabs,
  TabsList,
  TabsTrigger,
  Textarea,
  ThemeScope,
  TimeField,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
  Tree,
} from "nsh-longbridge";
import { AlignCenter, AlignLeft, AlignRight, ArrowUpRight, Bold, ChevronDown, ChevronLeft, ChevronRight, Italic, MousePointer2, Underline } from "nsh-icon-lucide";
import { componentPages } from "../catalog";
import { navigate } from "../router";
import { cssColor, numberOf } from "../theme";
import { Glyph } from "../ui/icons";
import { about, kinds, pageKind } from "../ui/kinds";
import { Page } from "../ui/layout";
import { columnWidth, contentWidth } from "../ui/screen";
import { DISPLAY, site } from "../ui/site";
import { ink } from "../ui/site-ui";

// ---------------------------------------------------------------- the theme's layers, drawn in place

/** A shadow tier of the library (`foundation`'s geometry, Tailwind's), in the theme's `shadow` color. */
function shadow(tier: number) {
  const c = (alpha: string) => `${cssColor("shadow").slice(0, 7)}${alpha}`;
  switch (Math.round(tier)) {
    case 1:
      return `0 1px 2px 0 ${c("0d")}`;
    case 2:
      return `0 1px 3px 0 ${c("1a")}, 0 1px 2px -1px ${c("1a")}`;
    case 3:
      return `0 4px 6px -1px ${c("1a")}, 0 2px 4px -2px ${c("1a")}`;
    case 4:
      return `0 10px 15px -3px ${c("1a")}, 0 4px 6px -4px ${c("1a")}`;
    default:
      return undefined;
  }
}

/** A popup's surface (a popover, a hover card, a menu), from the `popover-*` tokens. */
const popup = (padding = numberOf("popover-padding")) => ({
  padding,
  backgroundColor: cssColor("popover"),
  borderColor: cssColor("popover-border"),
  borderWidth: numberOf("border-width"),
  borderRadius: numberOf("popover-radius"),
  boxShadow: shadow(numberOf("popover-shadow")),
});

/** One row of a menu, from the `menu-*` tokens: `focus` lit as the pointer's row, `destructive` in its color. */
function MenuRow(props: { label: string; shortcut?: string; focus?: boolean; destructive?: boolean }) {
  const fg = () =>
    props.destructive
      ? cssColor("menu-item-destructive-foreground")
      : props.focus
        ? cssColor("menu-item-focus-foreground")
        : cssColor("popover-foreground");
  return (
    <View
      class="flex-row items-center justify-between"
      style={{
        height: numberOf("menu-item-height-md"),
        paddingHorizontal: numberOf("menu-item-padding-x"),
        borderRadius: numberOf("menu-item-radius"),
        backgroundColor: props.focus ? cssColor("menu-item-focus") : undefined,
      }}
    >
      <Text style={{ color: fg(), fontSize: numberOf("menu-item-font-size-md") }}>{props.label}</Text>
      <If when={props.shortcut}>
        <Text style={{ color: cssColor("menu-shortcut-foreground"), fontSize: numberOf("menu-shortcut-font-size"), letterSpacing: 1 }}>
          {props.shortcut!}
        </Text>
      </If>
    </View>
  );
}

function MenuSeparator() {
  const pad = numberOf("menu-padding");
  return <View style={{ height: 1, marginVertical: pad, marginHorizontal: -pad, backgroundColor: cssColor("menu-separator") }} />;
}

function Menu(props: { width: number; children?: JSX.Element }) {
  return <View style={{ ...popup(numberOf("menu-padding")), width: props.width }}>{props.children}</View>;
}

/** A tooltip's bubble, from the `tooltip-*` tokens. */
function Bubble(props: { children: string }) {
  return (
    <View
      class="self-center"
      style={{
        paddingHorizontal: numberOf("tooltip-padding-x"),
        paddingVertical: numberOf("tooltip-padding-y"),
        borderRadius: numberOf("tooltip-radius"),
        borderWidth: numberOf("tooltip-border-width"),
        borderColor: cssColor("tooltip-border"),
        backgroundColor: cssColor("tooltip"),
        boxShadow: shadow(numberOf("tooltip-shadow")),
      }}
    >
      <Text style={{ color: cssColor("tooltip-foreground"), fontSize: numberOf("tooltip-font-size"), lineHeight: 16 }}>{props.children}</Text>
    </View>
  );
}

/** A toast, from the `toast-*` tokens: a success, its Undo and the time it has left. */
function ToastPicture() {
  const pad = numberOf("toast-padding");
  return (
    <View
      class="w-[272px] overflow-hidden"
      style={{
        borderRadius: numberOf("toast-radius"),
        borderWidth: numberOf("border-width"),
        borderColor: cssColor("toast-border"),
        backgroundColor: cssColor("toast"),
        boxShadow: shadow(numberOf("toast-shadow")),
      }}
    >
      <View class="flex-row items-center" style={{ padding: pad, gap: numberOf("toast-gap") }}>
        <Icon name="circle-check" class="text-foreground" style={{ width: numberOf("toast-icon-size"), height: numberOf("toast-icon-size") }} />
        <View class="flex-1 gap-0.5">
          <Text style={{ color: cssColor("toast-foreground"), fontSize: numberOf("toast-font-size"), fontWeight: "500" }}>Event created</Text>
          <Text style={{ color: cssColor("toast-description-foreground"), fontSize: numberOf("toast-font-size") - 1 }}>Sunday at 9:00 AM</Text>
        </View>
        <Button size="xs" variant="outline">
          <Text>Undo</Text>
        </Button>
      </View>
      <View style={{ height: numberOf("toast-timer-height"), width: "62%", backgroundColor: cssColor("toast-timer") }} />
    </View>
  );
}

// ---------------------------------------------------------------- the previews

const fruits = [
  { value: "apple", title: "Apple" },
  { value: "banana", title: "Banana" },
  { value: "cherry", title: "Cherry" },
];

const frameworks = [
  { value: "astro", title: "Astro" },
  { value: "remix", title: "Remix" },
  { value: "next", title: "Next.js" },
];

const commands = [
  { id: "calendar", label: "Calendar", group: "Suggestions" },
  { id: "search", label: "Search emoji", group: "Suggestions" },
  { id: "settings", label: "Settings", group: "Suggestions", shortcut: "mod+s" },
];

const payments = [
  { status: "Success", email: "ken@example.com", amount: "$316.00" },
  { status: "Pending", email: "abe@example.com", amount: "$242.00" },
  { status: "Failed", email: "mia@example.com", amount: "$837.00" },
];

const files = [
  {
    id: "src",
    label: "src",
    children: [
      { id: "src/main.rs", label: "main.rs" },
      { id: "src/theme.rs", label: "theme.rs" },
    ],
  },
  { id: "Cargo.toml", label: "Cargo.toml" },
  { id: "README.md", label: "README.md" },
];

const tags = Array.from({ length: 12 }, (_, i) => `v1.2.0-beta.${12 - i}`);

/** A pane of the resizable preview: its name, muted, centered. */
function Pane(props: { label: string }) {
  return (
    <View class="flex-1 items-center justify-center">
      <Text class="text-xs text-muted-foreground">{props.label}</Text>
    </View>
  );
}

/** Each component's preview, by its page's id: small, centered; a live one keeps its state in its own signals. */
const previews: Record<string, () => JSX.Element> = {
  // ---------------------------------------------------------------- actions
  breadcrumb: () => (
    <Breadcrumb accessibilityLabel="Folders">
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink>
            <Text>Home</Text>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbLink>
            <Text>Components</Text>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <Text>Breadcrumb</Text>
          </BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  ),
  button: () => (
    <View class="flex-row items-center gap-2">
      <Button>
        <Text>Button</Text>
      </Button>
      <Button variant="outline">
        <Text>Outline</Text>
      </Button>
      <Button variant="ghost">
        <Text>Ghost</Text>
      </Button>
    </View>
  ),
  "button-group": () => {
    const page = signal(3);
    return (
      <ButtonGroup accessibilityLabel="Pages">
        <Button variant="outline" iconOnly accessibilityLabel="Previous" disabled={page() === 1} onPress={() => page.set(page() - 1)}>
          <Glyph icon={ChevronLeft} />
        </Button>
        <ButtonGroupText class="w-[76px] justify-center">
          <Text>{`${page()} of 12`}</Text>
        </ButtonGroupText>
        <Button variant="outline" iconOnly accessibilityLabel="Next" disabled={page() === 12} onPress={() => page.set(page() + 1)}>
          <Glyph icon={ChevronRight} />
        </Button>
      </ButtonGroup>
    );
  },
  command: () => (
    <View class="w-[260px]">
      <Command items={commands} placeholder="Type a command…" accessibilityLabel="Commands" />
    </View>
  ),
  "context-menu": () => (
    <View>
      <Menu width={188}>
        <MenuRow label="Open" />
        <MenuRow label="Rename" focus />
        <MenuRow label="Duplicate" />
        <MenuSeparator />
        <MenuRow label="Delete" destructive />
      </Menu>
      <View class="absolute" style={{ left: -10, top: -12 }}>
        <Glyph icon={MousePointer2} size={18} class="text-foreground" />
      </View>
    </View>
  ),
  "dropdown-menu": () => (
    <View class="gap-1.5">
      <Button variant="outline" class="self-start">
        <Text>Options</Text>
        <Glyph icon={ChevronDown} size={14} />
      </Button>
      <Menu width={196}>
        <MenuRow label="Profile" shortcut="⇧⌘P" focus />
        <MenuRow label="Settings" shortcut="⌘," />
        <MenuSeparator />
        <MenuRow label="Sign out" />
      </Menu>
    </View>
  ),
  pagination: () => {
    const page = signal(2);
    return <Pagination size="sm" page={page()} totalPages={8} onChange={({ page: next }) => page.set(next)} accessibilityLabel="Pages" />;
  },
  "selection-bar": () => (
    <View class="w-[272px] h-[96px]">
      <SelectionBar placement="container" size="sm" count={3} onClear={() => {}}>
        <SelectionBarAction icon="tag" label="Tags" />
        <SelectionBarAction icon="archive" label="Archive" />
        <SelectionBarSeparator />
        <SelectionBarAction icon="trash-2" iconOnly variant="destructive" label="Delete" />
      </SelectionBar>
    </View>
  ),
  stepper: () => {
    const step = signal(2);
    return (
      <View class="w-[300px] gap-5">
        <Stepper step={step()} selectable onChange={(e) => step.set(e.step)} accessibilityLabel="Steps">
          <StepperItem step={1}>Account</StepperItem>
          <StepperItem step={2}>Shipping</StepperItem>
          <StepperItem step={3}>Payment</StepperItem>
        </Stepper>
        <View class="flex-row justify-center gap-2">
          <Button size="sm" variant="outline" disabled={step() === 1} onPress={() => step.set(step() - 1)}>
            <Text>Back</Text>
          </Button>
          <Button size="sm" disabled={step() > 3} onPress={() => step.set(step() + 1)}>
            <Text>{step() === 3 ? "Finish" : "Next"}</Text>
          </Button>
        </View>
      </View>
    );
  },
  tabs: () => (
    <Tabs defaultValue="account">
      <TabsList accessibilityLabel="Settings">
        <TabsTrigger value="account">Account</TabsTrigger>
        <TabsTrigger value="password">Password</TabsTrigger>
        <TabsTrigger value="billing">Billing</TabsTrigger>
      </TabsList>
    </Tabs>
  ),
  toggle: () => {
    const on = signal(["bold"]);
    const flip = (id: string, pressed: boolean) => on.set(pressed ? [...on(), id] : on().filter((x) => x !== id));
    return (
      <View class="flex-row items-center gap-1">
        {[
          { id: "bold", label: "Bold", icon: Bold },
          { id: "italic", label: "Italic", icon: Italic },
          { id: "underline", label: "Underline", icon: Underline },
        ].map((t) => (
          <Toggle pressed={on().includes(t.id)} onChange={(e) => flip(t.id, e.pressed)} accessibilityLabel={t.label}>
            <Glyph icon={t.icon} />
          </Toggle>
        ))}
      </View>
    );
  },
  "toggle-group": () => (
    <ToggleGroup variant="outline" defaultValue={["left"]} accessibilityLabel="Alignment">
      <ToggleGroupItem value="left" accessibilityLabel="Left">
        <Glyph icon={AlignLeft} />
      </ToggleGroupItem>
      <ToggleGroupItem value="center" accessibilityLabel="Center">
        <Glyph icon={AlignCenter} />
      </ToggleGroupItem>
      <ToggleGroupItem value="right" accessibilityLabel="Right">
        <Glyph icon={AlignRight} />
      </ToggleGroupItem>
    </ToggleGroup>
  ),

  // ---------------------------------------------------------------- forms
  calendar: () => <Calendar size="xs" defaultValue="2026-12-18" class="rounded-lg border border-border" style={{ transform: "scale(0.84)" }} />,
  checkbox: () => {
    const terms = signal(true);
    const news = signal(false);
    return (
      <View class="gap-3">
        <Checkbox checked={terms()} onChange={(e) => terms.set(e.checked)}>
          <Text>Accept terms and conditions</Text>
        </Checkbox>
        <Checkbox checked={news()} onChange={(e) => news.set(e.checked)}>
          <Text>Email me about updates</Text>
        </Checkbox>
      </View>
    );
  },
  combobox: () => <Combobox class="w-[240px]" multiple items={frameworks} defaultValue={["astro", "remix"]} accessibilityLabel="Frameworks" />,
  "date-picker": () => <DatePicker class="w-[220px]" defaultValue="2026-12-18" accessibilityLabel="Due date" />,
  field: () => (
    <Field class="w-[240px]">
      <FieldLabel>
        <Text>Email</Text>
      </FieldLabel>
      <Input defaultValue="ada@example.com" accessibilityLabel="Email" />
      <FieldDescription>
        <Text>We never share it.</Text>
      </FieldDescription>
    </Field>
  ),
  input: () => (
    <View class="w-[240px] gap-3">
      <Input defaultValue="Ada Lovelace" accessibilityLabel="Name" />
      <Input placeholder="you@example.com" accessibilityLabel="Email" />
    </View>
  ),
  "input-group": () => (
    <InputGroup class="w-[240px]">
      <InputGroupAddon>
        <Icon name="search" />
      </InputGroupAddon>
      <Input placeholder="Search" accessibilityLabel="Search" />
      <InputGroupAddon align="inlineEnd">
        <Kbd>
          <Text>⌘K</Text>
        </Kbd>
      </InputGroupAddon>
    </InputGroup>
  ),
  label: () => (
    <View class="w-[240px] gap-2">
      <Label>
        <Text>Project name</Text>
      </Label>
      <Input defaultValue="Northwind" accessibilityLabel="Project name" />
    </View>
  ),
  "number-input": () => <NumberInput class="w-32" defaultValue={2} min={1} max={99} accessibilityLabel="Quantity" />,
  "radio-group": () => {
    const density = signal("comfortable");
    return (
    <RadioGroup value={density()} onChange={(e) => density.set(e.value)} accessibilityLabel="Density">
      <RadioGroupItem value="default">
        <Text>Default</Text>
      </RadioGroupItem>
      <RadioGroupItem value="comfortable">
        <Text>Comfortable</Text>
      </RadioGroupItem>
      <RadioGroupItem value="compact">
        <Text>Compact</Text>
      </RadioGroupItem>
    </RadioGroup>
    );
  },
  select: () => <Select class="w-[200px]" items={fruits} defaultValue="banana" accessibilityLabel="Fruit" />,
  slider: () => {
    const volume = signal(60);
    return (
      <View class="w-[240px] gap-3">
        <View class="flex-row justify-between">
          <Text class="text-sm font-medium text-foreground">Volume</Text>
          <Text class="text-sm text-muted-foreground tabular-nums">{String(Math.round(volume()))}</Text>
        </View>
        <Slider value={volume()} max={100} onChange={(e) => volume.set(e.value as number)} accessibilityLabel="Volume" />
      </View>
    );
  },
  switch: () => {
    const wifi = signal(true);
    const airplane = signal(false);
    return (
      <View class="gap-3">
        <Switch checked={wifi()} onChange={(e) => wifi.set(e.checked)}>
          <Text>Wi-Fi</Text>
        </Switch>
        <Switch checked={airplane()} onChange={(e) => airplane.set(e.checked)}>
          <Text>Airplane mode</Text>
        </Switch>
      </View>
    );
  },
  textarea: () => (
    // It grows as it is typed in, up to the preview's height, then scrolls.
    <Textarea
      class="w-[240px] max-h-[180px]"
      defaultValue="The new release looks great. One thing: the date picker opens behind the sheet."
      accessibilityLabel="Feedback"
    />
  ),
  "time-field": () => <TimeField defaultValue="09:30" accessibilityLabel="Reminder" />,

  // ---------------------------------------------------------------- overlays
  "alert-dialog": () => (
    <AlertDialogContent size="sm" class="w-[272px]">
      <AlertDialogHeader>
        <AlertDialogTitle>
          <Text>Delete this project?</Text>
        </AlertDialogTitle>
        <AlertDialogDescription>
          <Text>This can't be undone.</Text>
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>
          <Text>Cancel</Text>
        </AlertDialogCancel>
        <AlertDialogAction>
          <Text>Delete</Text>
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  ),
  dialog: () => (
    <DialogContent class="w-[272px]">
      <DialogHeader>
        <DialogTitle>
          <Text>Edit profile</Text>
        </DialogTitle>
        <DialogDescription>
          <Text>Changes are saved to your account.</Text>
        </DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <DialogClose>
          <Text>Cancel</Text>
        </DialogClose>
        <Button>
          <Text>Save</Text>
        </Button>
      </DialogFooter>
    </DialogContent>
  ),
  "hover-card": () => (
    <View class="items-center gap-2">
      <Text class="text-sm font-medium text-foreground underline">@nsh</Text>
      <View class="w-[248px] flex-row gap-3" style={popup()}>
        <Avatar name="Native Shell" />
        <View class="flex-1 gap-1">
          <Text style={{ color: cssColor("popover-foreground"), fontSize: 14, fontWeight: "600" }}>@nsh</Text>
          <Text style={{ color: cssColor("popover-description-foreground"), fontSize: 13, lineHeight: 18 }}>
            One native UI framework, every platform.
          </Text>
        </View>
      </View>
    </View>
  ),
  popover: () => (
    <View class="items-center gap-2">
      <Button variant="outline">
        <Text>Dimensions</Text>
      </Button>
      <View class="w-[232px] gap-3" style={popup()}>
        <View class="gap-1">
          <Text style={{ color: cssColor("popover-foreground"), fontSize: 14, fontWeight: "600" }}>Dimensions</Text>
          <Text style={{ color: cssColor("popover-description-foreground"), fontSize: 13 }}>Set the layer's size.</Text>
        </View>
        <View class="flex-row items-center gap-3">
          <Text class="w-12 text-sm text-foreground">Width</Text>
          <Input class="flex-1" size="sm" value="100%" accessibilityLabel="Width" />
        </View>
      </View>
    </View>
  ),
  sheet: () => (
    <View class="absolute inset-0 items-end bg-muted/40">
      <SheetContent class="h-full w-[200px]">
        <SheetHeader>
          <SheetTitle>
            <Text>Edit profile</Text>
          </SheetTitle>
          <SheetDescription>
            <Text>Make changes here.</Text>
          </SheetDescription>
        </SheetHeader>
      </SheetContent>
    </View>
  ),
  toast: () => <ToastPicture />,
  tooltip: () => (
    <View class="items-center gap-2">
      <Bubble>Add to library</Bubble>
      <Button variant="outline">
        <Text>Hover</Text>
      </Button>
    </View>
  ),

  // ---------------------------------------------------------------- display
  // One item open at most, in a box as tall as that: opening or closing one moves nothing around it.
  accordion: () => {
    const open = signal(["shipping"]);
    return (
      <View class="w-[272px]" style={{ height: ACCORDION }}>
        <Accordion value={open()} onChange={({ value }) => open.set(value)}>
          <AccordionItem value="shipping">
            <AccordionTrigger>Shipping options</AccordionTrigger>
            <AccordionPanel>Standard, express and overnight.</AccordionPanel>
          </AccordionItem>
          <AccordionItem value="returns">
            <AccordionTrigger>Return policy</AccordionTrigger>
            <AccordionPanel>Returns within 30 days.</AccordionPanel>
          </AccordionItem>
        </Accordion>
      </View>
    );
  },
  alert: () => (
    <Alert icon="circle-check" role="none" class="w-[272px]">
      <AlertTitle>
        <Text>Changes saved</Text>
      </AlertTitle>
      <AlertDescription>
        <Text>Your profile is up to date.</Text>
      </AlertDescription>
    </Alert>
  ),
  avatar: () => (
    <View class="flex-row items-center gap-6">
      <Avatar name="Ada Lovelace" size="lg">
        <AvatarBadge style={{ backgroundColor: cssColor("success") }} />
      </Avatar>
      <AvatarGroup
        size="lg"
        limit={3}
        total={8}
        accessibilityLabel="Team"
        overflow={
          <AvatarGroupCount>
            <Text>+5</Text>
          </AvatarGroupCount>
        }
      >
        <Avatar name="Mia Chen" />
        <Avatar name="Leo Park" />
        <Avatar name="Zoe Ruiz" />
      </AvatarGroup>
    </View>
  ),
  badge: () => (
    <View class="flex-row flex-wrap items-center justify-center gap-2">
      <Badge>
        <Text>Badge</Text>
      </Badge>
      <Badge variant="secondary">
        <Text>Secondary</Text>
      </Badge>
      <Badge variant="outline">
        <Text>Outline</Text>
      </Badge>
      <Badge variant="destructive">
        <Text>Overdue</Text>
      </Badge>
    </View>
  ),
  card: () => (
    <Card class="w-[248px]">
      <CardHeader>
        <CardTitle>
          <Text>Storage</Text>
        </CardTitle>
        <CardDescription>
          <Text>72 GB of 100 GB used.</Text>
        </CardDescription>
      </CardHeader>
      <CardFooter>
        <Button size="sm" variant="outline">
          <Text>Manage</Text>
        </Button>
      </CardFooter>
    </Card>
  ),
  "data-table": () => {
    const sort = signal<DataTableSort | null>({ key: "amount", direction: "descending" });
    const picked = signal<string[]>([]);
    const rows = () => {
      const s = sort();
      if (!s?.direction) return payments;
      const n = (p: (typeof payments)[number]) => Number(p.amount.replace(/[$,]/g, ""));
      return [...payments].sort((a, b) => (s.direction === "ascending" ? n(a) - n(b) : n(b) - n(a)));
    };
    return (
      <DataTable
        class="h-[146px] w-[300px]"
        accessibilityLabel="Payments"
        columns={[
          { key: "email", title: "Email", grow: 1 },
          { key: "amount", title: "Amount", align: "end", width: 96, sortable: true },
        ]}
        data={rows()}
        sort={sort()}
        onSortChange={({ sort: next }) => sort.set(next)}
        rowSelectable={false}
        checkboxColumn
        checkedRows={rows().map((p) => picked().includes(p.email))}
        onCheckedChange={({ row, checked }) => {
          const id = rows()[row].email;
          picked.set(checked ? [...picked(), id] : picked().filter((x) => x !== id));
        }}
        onCheckedAllChange={({ checked }) => picked.set(checked ? payments.map((p) => p.email) : [])}
      />
    );
  },
  "description-list": () => (
    <DescriptionList class="w-[220px]" size="sm" accessibilityLabel="Order">
      <DescriptionItem>
        <DescriptionTerm class="w-[72px]">
          <Text>Status</Text>
        </DescriptionTerm>
        <DescriptionDetails>
          <Text>Shipped</Text>
        </DescriptionDetails>
      </DescriptionItem>
      <DescriptionItem>
        <DescriptionTerm class="w-[72px]">
          <Text>Placed</Text>
        </DescriptionTerm>
        <DescriptionDetails>
          <Text>Dec 12, 2026</Text>
        </DescriptionDetails>
      </DescriptionItem>
      <DescriptionItem>
        <DescriptionTerm class="w-[72px]">
          <Text>Total</Text>
        </DescriptionTerm>
        <DescriptionDetails>
          <Text>$1,280.00</Text>
        </DescriptionDetails>
      </DescriptionItem>
    </DescriptionList>
  ),
  empty: () => (
    <Empty class="p-0">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Icon name="archive" />
        </EmptyMedia>
        <EmptyTitle>
          <Text>No projects yet</Text>
        </EmptyTitle>
        <EmptyDescription>
          <Text>Create one to get started.</Text>
        </EmptyDescription>
      </EmptyHeader>
    </Empty>
  ),
  item: () => (
    <Item variant="outline" size="sm" class="w-[300px]">
      <ItemMedia variant="icon">
        <Icon name="circle-check" />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>
          <Text>Profile verified</Text>
        </ItemTitle>
        <ItemDescription>
          <Text>Your details are up to date.</Text>
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        <Button variant="outline" size="xs">
          <Text>Review</Text>
        </Button>
      </ItemActions>
    </Item>
  ),
  kbd: () => (
    <View class="flex-row items-center gap-4">
      <KbdGroup>
        <Kbd>
          <Text>⌘</Text>
        </Kbd>
        <Kbd>
          <Text>K</Text>
        </Kbd>
      </KbdGroup>
      <KbdGroup>
        <Kbd>
          <Text>Ctrl</Text>
        </Kbd>
        <Kbd>
          <Text>Shift</Text>
        </Kbd>
        <Kbd>
          <Text>P</Text>
        </Kbd>
      </KbdGroup>
    </View>
  ),
  progress: () => (
    <View class="w-[240px] gap-3">
      <View class="flex-row justify-between">
        <Text class="text-sm font-medium text-foreground">Uploading</Text>
        <Text class="text-sm text-muted-foreground">66%</Text>
      </View>
      <Progress value={66} accessibilityLabel="Uploading" />
    </View>
  ),
  resizable: () => (
    <View class="h-[136px] w-[272px] overflow-hidden rounded-lg border border-border">
      <ResizablePanelGroup handleThumb handleAccessibilityLabel="Sidebar width">
        <ResizablePanel preferredSize={96}>
          <Pane label="Sidebar" />
        </ResizablePanel>
        <ResizablePanel>
          <Pane label="Content" />
        </ResizablePanel>
      </ResizablePanelGroup>
    </View>
  ),
  "scroll-area": () => (
    <ScrollArea class="h-[150px] w-[200px] rounded-md border border-border" mode="always">
      <View class="px-4 py-3">
        <Text class="mb-3 text-sm font-medium text-foreground">Tags</Text>
        {tags.map((tag, i) => (
          <View>
            <If when={i > 0}>
              <Separator class="my-2" />
            </If>
            <Text class="text-sm text-foreground">{tag}</Text>
          </View>
        ))}
      </View>
    </ScrollArea>
  ),
  separator: () => (
    <View class="w-[240px] gap-3">
      <View class="gap-1">
        <Text class="text-sm font-medium text-foreground">Native Shell</Text>
        <Text class="text-sm text-muted-foreground">One UI framework, every platform.</Text>
      </View>
      <Separator />
      <View class="h-5 flex-row items-center gap-3">
        <Text class="text-sm text-foreground">Blog</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm text-foreground">Docs</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm text-foreground">Source</Text>
      </View>
    </View>
  ),
  shimmer: () => (
    <Shimmer class="text-lg font-medium">Thinking it through…</Shimmer>
  ),
  skeleton: () => (
    <View class="w-[240px] flex-row items-center gap-4">
      <Skeleton class="size-12 rounded-full" />
      <View class="flex-1 gap-2">
        <Skeleton class="h-4 w-full" />
        <Skeleton class="h-4 w-3/4" />
      </View>
    </View>
  ),
  spinner: () => (
    <View class="flex-row items-center gap-4">
      <Spinner class="size-6" />
      <Button variant="outline" disabled>
        <Spinner />
        <Text>Please wait</Text>
      </Button>
    </View>
  ),
  table: () => (
    <View class="w-[272px]">
      <Table accessibilityLabel="Invoices">
        <TableHeader>
          <TableRow>
            <TableHead>
              <Text>Invoice</Text>
            </TableHead>
            <TableHead>
              <Text>Status</Text>
            </TableHead>
            <TableHead class="items-end">
              <Text>Amount</Text>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {[
            ["INV001", "Paid", "$250.00"],
            ["INV002", "Pending", "$150.00"],
            ["INV003", "Unpaid", "$350.00"],
          ].map(([id, status, amount]) => (
            <TableRow>
              <TableCell>
                <Text class="font-medium">{id}</Text>
              </TableCell>
              <TableCell>
                <Text>{status}</Text>
              </TableCell>
              <TableCell class="items-end">
                <Text>{amount}</Text>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </View>
  ),
  tree: () => (
    <Tree
      class="h-[150px] w-[200px]"
      size="sm"
      items={files}
      defaultExpanded={["src"]}
      defaultSelected="src/main.rs"
      accessibilityLabel="Files"
    />
  ),
};

/**
 * Loops stand still in the previews, and what enters with a motion is
 * already there: a page of 52 previews draws once and is done. Spinner and
 * Shimmer keep theirs: their motion is what they show.
 */
const still: Record<string, string> = {
  "skeleton-animate": "0",
  "progress-animate": "0",
  "selection-bar-animate": "0",
};

/** A preview's height: every card's the same. */
const PREVIEW = 228;
const RADIUS = 14;
const GAP = 20;
/** The accordion's box: its two titles and the one panel open. */
const ACCORDION = 132;

/** The previews whose ground is the dimmed page under a modal layer. */
const dimmed = new Set(["alert-dialog", "dialog", "sheet"]);

/**
 * The previews that work: their controls take the pointer, the keyboard and
 * the screen reader as on the component's page, and the card's foot is the
 * way to that page. The others are pictures, and the whole card is the way.
 */
const live = new Set([
  "breadcrumb",
  "button",
  "button-group",
  "pagination",
  "stepper",
  "tabs",
  "toggle",
  "toggle-group",
  "calendar",
  "checkbox",
  "combobox",
  "date-picker",
  "field",
  "input",
  "input-group",
  "label",
  "number-input",
  "radio-group",
  "select",
  "slider",
  "switch",
  "textarea",
  "time-field",
  "accordion",
  "data-table",
  "resizable",
  "scroll-area",
  "tree",
]);

/** A card's foot: the component's name and its line. */
function CardFoot(props: { label: string; line: string }) {
  const s = () => site();
  return (
    <View class="gap-1" style={{ paddingHorizontal: 18, paddingTop: 14, paddingBottom: 16 }}>
      <Text style={{ fontFamily: DISPLAY, color: s().ink, fontSize: 15, lineHeight: 20, fontWeight: "600", letterSpacing: -0.2 }}>
        {props.label}
      </Text>
      <Text class="truncate" style={{ color: s().muted, fontSize: 13.5, lineHeight: 20 }}>
        {props.line}
      </Text>
    </View>
  );
}

/**
 * "Open ↗", floating in the card's top right corner once the card is hovered
 * (or the button has the keyboard's focus): the way to the component's page.
 * On a card whose preview works it is a link of its own; on a picture card,
 * where the whole card is the link, it only shows where a press goes.
 */
function OpenButton(props: { id: string; label: string; shown: boolean; link: boolean }) {
  const s = () => site();
  const linkProps = props.link
    ? {
        role: "link" as const,
        accessibilityLabel: `Open ${props.label}`,
        onPress: () => navigate(props.id),
        focusVisibleStyle: { opacity: 1, boxShadow: `0 0 0 3px ${cssColor("ring").slice(0, 7)}80` },
      }
    : { accessibilityElementsHidden: true, pointerEvents: "none" as const };
  return (
    <View class="absolute" style={{ top: 10, right: 10 }}>
      <View
        class="flex-row items-center gap-1"
        style={{
          height: 28,
          paddingLeft: 10,
          paddingRight: 8,
          borderRadius: 999,
          borderWidth: 1,
          borderColor: s().border,
          backgroundColor: s().card,
          boxShadow: "0 1px 2px #0000000f, 0 6px 16px -8px #00000033",
          opacity: props.shown ? 1 : 0,
          cursor: "pointer",
        }}
        hoverStyle={{ backgroundColor: s().hover, borderColor: s().input }}
        {...linkProps}
      >
        <Text style={{ color: s().ink, fontSize: 12.5, lineHeight: 16, fontWeight: "560" }}>Open</Text>
        <Glyph icon={ArrowUpRight} size={13} class={ink(s().ink)} />
      </View>
    </View>
  );
}

function ComponentCard(props: { id: string; label: string; width: number }) {
  const s = () => site();
  const line = about[props.id]?.[1] ?? "";
  const preview = previews[props.id];
  const working = live.has(props.id);
  const inner = RADIUS - 1;
  const hover = signal(false);
  const stage = (
    <View
      class={`items-center justify-center overflow-hidden ${dimmed.has(props.id) ? "bg-muted/40" : "bg-background"}`}
      style={{
        height: PREVIEW,
        padding: 12,
        borderTopLeftRadius: inner,
        borderTopRightRadius: inner,
        borderBottomWidth: 1,
        borderColor: s().line,
        pointerEvents: working ? undefined : "none",
      }}
      accessibilityElementsHidden={!working}
    >
      {preview ? preview() : null}
    </View>
  );
  const frame = {
    width: props.width,
    borderRadius: RADIUS,
    borderWidth: 1,
    borderColor: s().border,
    backgroundColor: s().card,
    boxShadow: "0 1px 2px #0000000a, 0 4px 16px -8px #00000014",
  };
  const lift = { borderColor: s().input, boxShadow: "0 1px 2px #0000000f, 0 12px 28px -12px #00000033" };
  if (working) {
    // The preview takes its own presses; "Open" and the foot are the links.
    return (
      <View
        class="overflow-hidden"
        style={frame}
        hoverStyle={lift}
        onMouseEnter={() => hover.set(true)}
        onMouseLeave={() => hover.set(false)}
      >
        {stage}
        <View
          style={{ borderBottomLeftRadius: inner, borderBottomRightRadius: inner, cursor: "pointer" }}
          accessibilityElementsHidden
          onPress={() => navigate(props.id)}
        >
          <CardFoot label={props.label} line={line} />
        </View>
        <OpenButton id={props.id} label={props.label} shown={hover()} link />
      </View>
    );
  }
  return (
    <View
      class="overflow-hidden"
      style={{ ...frame, cursor: "pointer" }}
      hoverStyle={lift}
      // The ring as the site's (`focusRing`), but beside the card's own shadow, which an inline style would hide it under.
      focusVisibleStyle={{ boxShadow: `0 0 0 3px ${cssColor("ring").slice(0, 7)}80, ${frame.boxShadow}` }}
      role="link"
      accessibilityLabel={props.label}
      accessibilityHint={line}
      onMouseEnter={() => hover.set(true)}
      onMouseLeave={() => hover.set(false)}
      onPress={() => navigate(props.id)}
    >
      {stage}
      <CardFoot label={props.label} line={line} />
      <OpenButton id={props.id} label={props.label} shown={hover()} link={false} />
    </View>
  );
}

/** A kind's heading: its name, the count beside it in the faint ink. */
function KindHeading(props: { kind: string; count: number }) {
  return (
    <View class="flex-row items-baseline gap-2.5">
      <Text style={{ fontFamily: DISPLAY, color: site().ink, fontSize: 22, lineHeight: 28, fontWeight: "600", letterSpacing: -0.5 }}>
        {props.kind}
      </Text>
      <Text style={{ fontFamily: DISPLAY, color: site().faint, fontSize: 22, lineHeight: 28, fontWeight: "400", letterSpacing: -0.5 }}>
        {String(props.count)}
      </Text>
    </View>
  );
}

export function ComponentsPage() {
  const columns = () => {
    const w = contentWidth(true);
    return w >= 880 ? 3 : w >= 560 ? 2 : 1;
  };
  const width = () => columnWidth(contentWidth(true), columns(), GAP);
  const groups = kinds.map((k) => ({ kind: k, pages: componentPages.filter((p) => pageKind(p.id) === k) }));
  return (
    <Page
      eyebrow="Overview"
      title="Components"
      description={`${componentPages.length} components, by what they do. Every preview is the component itself, drawn by the theme: pick another one in the Theme menu and they all follow. Try the controls right here.`}
    >
      <ThemeScope tokens={still}>
        <View class="gap-16">
          {groups.map((g) => (
            <View class="gap-6">
              <KindHeading kind={g.kind} count={g.pages.length} />
              <View class="flex-row flex-wrap" style={{ gap: GAP }}>
                {g.pages.map((p) => (
                  <ComponentCard id={p.id} label={p.label} width={width()} />
                ))}
              </View>
            </View>
          ))}
        </View>
      </ThemeScope>
    </Page>
  );
}

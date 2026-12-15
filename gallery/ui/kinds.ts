// Each component's kind and one line about it: how the home page lists the
// components and the sidebar groups them (the website's
// `website/src/lib/components.ts` has the same kinds).

import { site } from "./site";

export type Kind = "Actions" | "Forms" | "Overlays" | "Display";

export const kinds: Kind[] = ["Actions", "Forms", "Overlays", "Display"];

/** Each kind's dot: the site's citrus, its info blue and warning amber, and a quiet gray (no purple: nsh.dev keeps it for code). */
export const kindColors = (): Record<Kind, string> =>
  site().ground === "#0e1016"
    ? { Actions: "#c8f26d", Forms: "#7ea8ff", Overlays: "#ffb547", Display: "#6b6f76" }
    : { Actions: "#7cb015", Forms: "#3d63d1", Overlays: "#d08a1c", Display: "#9a9da3" };

/** A component page's kind and line, by its id. */
export const about: Record<string, [Kind, string]> = {
  accordion: ["Display", "Sections that open under their titles."],
  alert: ["Display", "A notice in the page, with an icon."],
  "alert-dialog": ["Overlays", "Confirms what can't be undone."],
  avatar: ["Display", "A face or initials, alone or grouped."],
  badge: ["Display", "A small pill for a status or a count."],
  breadcrumb: ["Actions", "Links up the levels above a page."],
  button: ["Actions", "Six variants, four sizes, icons."],
  "button-group": ["Actions", "Buttons, a split button, a field, joined."],
  calendar: ["Forms", "A month to pick a day or a range in."],
  card: ["Display", "A surface with header, body, actions."],
  checkbox: ["Forms", "On, off or mixed, with its label."],
  combobox: ["Forms", "Filters a long list as you type."],
  command: ["Actions", "A command palette: search, then run."],
  "context-menu": ["Actions", "The actions of a row, at the pointer."],
  "data-table": ["Display", "Sort, select and resize columns."],
  "date-picker": ["Forms", "A field that opens a calendar."],
  "description-list": ["Display", "Terms and their details, side by side."],
  dialog: ["Overlays", "A modal panel that holds the focus."],
  "dropdown-menu": ["Actions", "Commands and settings in a menu."],
  empty: ["Display", "What is missing, and what to do next."],
  field: ["Forms", "Label, control, help and error."],
  "hover-card": ["Overlays", "A preview while the pointer rests on a link."],
  input: ["Forms", "One line of text, in all its states."],
  "input-group": ["Forms", "An input with icons, text or buttons inside."],
  item: ["Display", "A list row: media, words, actions."],
  kbd: ["Display", "A key or a shortcut: ⌘K, Ctrl+K."],
  label: ["Forms", "Names a control; a press focuses it."],
  "number-input": ["Forms", "A number typed or stepped, − and +."],
  pagination: ["Actions", "Moves through the pages of a list."],
  popover: ["Overlays", "Rich content beside its trigger."],
  progress: ["Display", "How far along a task is."],
  "radio-group": ["Forms", "One choice of a few, all in view."],
  resizable: ["Display", "Panels the user resizes by dragging."],
  "scroll-area": ["Display", "A region that scrolls, with thin bars."],
  select: ["Forms", "One choice from a list, searchable."],
  "selection-bar": ["Actions", "What to do with the items picked."],
  separator: ["Display", "A hairline between groups of content."],
  sheet: ["Overlays", "A panel that slides in from an edge."],
  shimmer: ["Display", "Words that shimmer while the app waits."],
  skeleton: ["Display", "The shape of content while it loads."],
  slider: ["Forms", "A value or a range along a track."],
  spinner: ["Display", "Work under way, with no known end."],
  stepper: ["Actions", "Where the user is in a flow of steps."],
  switch: ["Forms", "A setting that takes effect at once."],
  table: ["Display", "Rows and columns the app writes."],
  tabs: ["Actions", "Views of one page, one at a time."],
  textarea: ["Forms", "Lines of text that grow as you type."],
  "time-field": ["Forms", "A time of day, typed a segment at a time."],
  toast: ["Overlays", "A brief note, and the time it has left."],
  toggle: ["Actions", "A button that stays on or off."],
  "toggle-group": ["Actions", "A set of toggles, one or several on."],
  tooltip: ["Overlays", "A short hint where the pointer rests."],
  tree: ["Display", "Folders that expand, an item selected."],
};

/** The kind of component page `id` (Display when unlisted). */
export const pageKind = (id: string): Kind => about[id]?.[0] ?? "Display";

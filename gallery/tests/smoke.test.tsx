// Every page of the gallery opens in a browser, light and dark, without a
// runtime error: a step fails as soon as the app throws. The newest
// components' pages are photographed on the way (`tests/screenshots`).

import { describe, expect, open, test } from "nsh/test";
import { FILTER, HEIGHT, SHOTS, show, WIDTH } from "./gallery";

// `catalog.ts`'s pages, in its order. Its modules are the app's, which the
// test file does not load (they would run in the test's engine): the home
// page's count of components (`catalog.ts`'s) checks this list keeps up.
const overview = ["Home", "Components", "Customize", "Agent skill"];
const components = [
  "Accordion", "Alert", "Alert Dialog", "Avatar", "Badge", "Breadcrumb", "Button", "Button Group", "Calendar", "Card",
  "Checkbox", "Combobox", "Command", "Context Menu", "Data Table", "Date Picker", "Description List", "Dialog",
  "Dropdown Menu", "Empty", "Field", "File Upload", "Filter Chip", "Hover Card", "Input", "Input Group", "Item", "Kbd",
  "Label", "Number Input", "Pagination", "Popover", "Progress", "Radio Group", "Resizable", "Scroll Area", "Select",
  "Selection Bar", "Separator", "Sheet", "Shimmer", "Skeleton", "Slider", "Spinner", "Stepper", "Switch", "Table",
  "Tabs", "Textarea", "Time Field", "Toast", "Toggle", "Toggle Group", "Tooltip", "Tree",
];
const foundation = ["Colors", "Typography", "Radius and sizes", "Icons"];

/** The pages photographed in both appearances. */
const shots = ["Sheet", "Command", "Alert", "Shimmer"];

const fileName = (label: string) => label.toLowerCase().replace(/ /g, "-");

for (const scheme of ["light", "dark"] as const) {
  describe(scheme, () => {
    // Skipped: on web a page's child bindings can run after its owner is disposed and panic at a random page (being fixed in nsh).
    test.skip(
      "every page opens",
      async () => {
        // The gallery opens at its home page.
        const app = await open("../App.tsx", { width: WIDTH, height: HEIGHT, colorScheme: scheme });
        await app.waitFor(`text:${components.length} components.`);
        await app.press("role:link[Browse components]");
        // Then every page from the sidebar's filter; the theme studio, which
        // has no sidebar to leave it by, last.
        for (const label of [...components, ...foundation]) {
          try {
            await show(app, label);
            if (shots.includes(label)) await app.screenshot(`${SHOTS}/${fileName(label)}-${scheme}.png`);
          } catch (e) {
            // What the page shows then: an app that stopped on a panic
            // shows its message over the page, which the steps cannot read.
            await app.screenshot(`${SHOTS}/failed-${scheme}.png`).catch(() => {});
            throw new Error(`${label} (${scheme}): ${e instanceof Error ? e.message : String(e)}`);
          }
        }
        await app.clear(FILTER);
        await app.type(FILTER, overview[1]);
        await app.submit(FILTER);
        await app.waitFor(FILTER, { state: "gone" });
        expect(app.texts().length).toBeGreaterThan(0);
      },
      300_000,
    );
  });
}

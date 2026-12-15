// The Tabs page in a browser: a list with a "More" menu keeps the tabs that
// fit in its row and lists the others; choosing one brings it into the row.

import { describe, expect, test } from "nsh/test";
import { box, openPage, TIMEOUT } from "./gallery";

/** The `overflow="menu"` demo's list, eight tabs in a narrower column. */
const LIST = "label:Project sections";
const MORE = `${LIST} >> role:button[More]`;

describe("Tabs", () => {
  test("tabs that do not fit go to a More menu, and choosing one brings it back", async () => {
    const app = await openPage("Tabs");
    await app.waitFor(MORE);
    const shown = app.count(`${LIST} >> role:tab`);
    expect(shown).toBeGreaterThan(0);
    expect(shown).toBeLessThan(8);
    // The row, its button included, stays inside the column (`max-w-md`).
    const list = box(app, LIST);
    const more = box(app, MORE);
    expect(more.x + more.width).toBeLessThanOrEqual(list.x + list.width + 0.5);
    expect(list.width).toBeLessThanOrEqual(448.5);
    // The last tab is in the menu; chosen, it is selected and in the row.
    expect(app.shows(`${LIST} >> role:tab[Integrations]`)).toBe(false);
    await app.press(MORE);
    await app.waitFor("role:menuitemradio[Integrations]");
    expect(app.shows("role:menuitemradio[Overview]")).toBe(false);
    await app.press("role:menuitemradio[Integrations]");
    await app.waitFor("text:Selected: integrations");
    await app.waitFor(`${LIST} >> role:tab[Integrations]`);
    expect(app.accessibility(`${LIST} >> role:tab[Integrations]`)?.selected).toBe(true);
  }, TIMEOUT);
});

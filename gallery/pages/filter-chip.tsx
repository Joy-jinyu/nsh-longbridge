// The FilterChip page: a list's filter bar, states, sizes, and the chip as
// the trigger of a menu or a popover.

import { signal, Text, View } from "nsh";
import {
  Button,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  FilterChip,
  Input,
  type Size,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];
const statuses = ["Open", "Waiting", "Resolved", "Closed"];
const owners = ["Me", "Ana", "Kofi", "Lin"];
const periods = ["Today", "Last 7 days", "Last 30 days", "This year"];

export function FilterChipPage() {
  return (
    <Page
      eyebrow="Components"
      title="Filter Chip"
      description="A filter of a list as a compact pill: it names the filter, shows its value once applied, and clears it. The trigger of the menu or popover that holds the choices."
    >
      <Demo hero>
        <FilterBar />
      </Demo>

      <Section title="States" description="Not applied, it names the filter. Applied, it shows the value on a neutral fill; under the pointer the chevron becomes a clear button (always shown on touch screens).">
        <Demos>
          <Demo row label="Not applied, applied, long value, disabled">
            <FilterChip label="Owner" />
            <FilterChip label="Status" valueText="Resolved" />
            <View class="w-44">
              <FilterChip label="Tags" valueText="Billing, Refunds, Escalated" />
            </View>
            <FilterChip label="Region" valueText="EU" disabled />
          </Demo>
          <Demo row label="cleanable={false}">
            <FilterChip label="Period" valueText="Last 30 days" cleanable={false} />
          </Demo>
        </Demos>
      </Section>

      <Section title="Sizes" description="xs to lg, as the other controls: height, text, icons and padding together.">
        <Demo row>
          {sizes.map((size) => (
            <FilterChip size={size} label="Status" valueText="Open" />
          ))}
        </Demo>
      </Section>

      <TokensSection prefix="filter-chip" component="FilterChip" />
    </Page>
  );
}

function FilterBar() {
  const status = signal<string | null>("Open");
  const owners_ = signal<string[]>([]);
  const period = signal<string | null>(null);
  const applied = () => (status() ? 1 : 0) + (owners_().length ? 1 : 0) + (period() ? 1 : 0);
  const ownerText = () => {
    const o = owners_();
    return o.length === 0 ? null : o.length === 1 ? o[0] : `${o.length} selected`;
  };
  return (
    <View class="w-full max-w-[640px] gap-3">
      <View class="flex-row flex-wrap items-center gap-2">
        <View class="w-56">
          <Input size="md" placeholder="Search tickets" />
        </View>
        <DropdownMenu
          align="start"
          trigger={<FilterChip label="Status" valueText={status()} onClear={() => status.set(null)} />}
        >
          <DropdownMenuRadioGroup value={status() ?? ""} onChange={(e) => status.set(e.value)}>
            {statuses.map((s) => (
              <DropdownMenuRadioItem value={s}>
                <Text>{s}</Text>
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenu>
        <DropdownMenu
          align="start"
          trigger={<FilterChip label="Owner" valueText={ownerText()} onClear={() => owners_.set([])} />}
        >
          {owners.map((o) => (
            <DropdownMenuCheckboxItem
              checked={owners_().includes(o)}
              onChange={(e) => owners_.set(e.checked ? [...owners_(), o] : owners_().filter((x) => x !== o))}
            >
              <Text>{o}</Text>
            </DropdownMenuCheckboxItem>
          ))}
        </DropdownMenu>
        <DropdownMenu
          align="start"
          trigger={<FilterChip label="Created" valueText={period()} onClear={() => period.set(null)} />}
        >
          <DropdownMenuRadioGroup value={period() ?? ""} onChange={(e) => period.set(e.value)}>
            {periods.map((p) => (
              <DropdownMenuRadioItem value={p}>
                <Text>{p}</Text>
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenu>
        {applied() >= 2 ? (
          <Button
            size="sm"
            variant="link"
            onPress={() => {
              status.set(null);
              owners_.set([]);
              period.set(null);
            }}
          >
            <Text>Clear filters</Text>
          </Button>
        ) : null}
      </View>
      <Text class="text-sm text-muted-foreground">
        {applied() === 0 ? "All tickets" : `${applied()} filter${applied() > 1 ? "s" : ""} applied`}
      </Text>
    </View>
  );
}

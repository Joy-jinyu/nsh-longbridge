// The Description List page: an order's details in a card, terms above in two
// columns, the sizes, edges between rows, a scoped term width.

import { Text, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  DescriptionDetails,
  DescriptionItem,
  DescriptionList,
  DescriptionTerm,
  ThemeScope,
  Tooltip,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes = ["xs", "sm", "md", "lg"] as const;

const file = [
  { term: "Size", details: "2.4 MB" },
  { term: "Created", details: "Mar 12, 2026" },
  { term: "Modified", details: "Dec 1, 2026" },
  { term: "Owner", details: "Ada Lovelace" },
];

function Pair(props: { term: string; details: string }) {
  return (
    <DescriptionItem>
      <DescriptionTerm>
        <Text>{props.term}</Text>
      </DescriptionTerm>
      <DescriptionDetails>
        <Text>{props.details}</Text>
      </DescriptionDetails>
    </DescriptionItem>
  );
}

function OrderCard() {
  return (
    <Card class="w-full max-w-[440px]">
      <CardHeader>
        <CardTitle>
          <Text>Order A-1024</Text>
        </CardTitle>
        <CardDescription>
          <Text>Placed on Dec 12, 2026.</Text>
        </CardDescription>
      </CardHeader>
      <CardContent>
        <DescriptionList accessibilityLabel="Order details">
          <DescriptionItem>
            <DescriptionTerm>
              <Text>Status</Text>
            </DescriptionTerm>
            <DescriptionDetails>
              <Badge variant="secondary">
                <Text>Shipped</Text>
              </Badge>
            </DescriptionDetails>
          </DescriptionItem>
          <Pair term="Customer" details="Ada Lovelace" />
          <DescriptionItem>
            <DescriptionTerm>
              <Text>Tracking</Text>
            </DescriptionTerm>
            <DescriptionDetails>
              <View class="flex-row items-center gap-2">
                <Text class="tabular-nums">1Z 999 AA1 0123 4567 84</Text>
                <Button
                  size="xs"
                  variant="ghost"
                  icon="copy"
                  iconOnly
                  accessibilityLabel="Copy tracking number"
                  tooltip={
                    <Tooltip>
                      <Text>Copy tracking number</Text>
                    </Tooltip>
                  }
                />
              </View>
            </DescriptionDetails>
          </DescriptionItem>
          <Pair term="Shipping address" details="12 St James's Square, London SW1Y 4LB, United Kingdom" />
          <DescriptionItem>
            <DescriptionTerm>
              <Text>Total</Text>
            </DescriptionTerm>
            <DescriptionDetails>
              <Text class="font-medium tabular-nums">$1,280.00</Text>
            </DescriptionDetails>
          </DescriptionItem>
        </DescriptionList>
      </CardContent>
    </Card>
  );
}

export function DescriptionListPage() {
  return (
    <Page
      eyebrow="Components"
      title="Description List"
      description="Read-only term and details pairs: each term beside its details or above them, in one column or several. Not interactive."
    >
      <Demo hero>
        <OrderCard />
      </Demo>

      <Section title="Above, in columns" description='orientation="vertical" puts each term above its details; columns={2} fills two equal columns row by row. An item spans both with class="col-span-2".'>
        <Demo>
          <DescriptionList class="max-w-[520px]" orientation="vertical" columns={2} accessibilityLabel="Profile">
            <Pair term="Name" details="Ada Lovelace" />
            <Pair term="Role" details="Analyst" />
            <Pair term="Email" details="ada@example.com" />
            <Pair term="Phone" details="+44 20 7946 0000" />
            <DescriptionItem class="col-span-2">
              <DescriptionTerm>
                <Text>About</Text>
              </DescriptionTerm>
              <DescriptionDetails>
                <Text>Writes the notes that explain how the engine computes, and which numbers it can reach.</Text>
              </DescriptionDetails>
            </DescriptionItem>
          </DescriptionList>
        </Demo>
      </Section>

      <Section title="Sizes" description="size sets the text of the terms and details as a control's of that size: 12, 14, 14, 16. The same on touch screens.">
        <Demos>
          {sizes.map((size) => (
            <Demo label={size}>
              <DescriptionList class="w-[256px]" size={size}>
                <Pair term="Size" details="2.4 MB" />
                <Pair term="Modified" details="Dec 1, 2026" />
              </DescriptionList>
            </Demo>
          ))}
        </Demos>
      </Section>

      <Section title="Edges between rows" description="No variant: border-b and pb-3 on the items, removed from the last, draw a line between rows.">
        <Demo>
          <DescriptionList class="max-w-[440px]">
            {file.map((f) => (
              <DescriptionItem class="border-b border-border pb-3 last:border-b-0 last:pb-0">
                <DescriptionTerm>
                  <Text>{f.term}</Text>
                </DescriptionTerm>
                <DescriptionDetails>
                  <Text>{f.details}</Text>
                </DescriptionDetails>
              </DescriptionItem>
            ))}
          </DescriptionList>
        </Demo>
      </Section>

      <Section title="Scoped tokens" description="Narrow terms and tight rows for a side panel: two tokens in a ThemeScope around it.">
        <Demos>
          <Demo label="Default">
            <DescriptionList class="w-[280px]">
              {file.map((f) => (
                <Pair term={f.term} details={f.details} />
              ))}
            </DescriptionList>
          </Demo>
          <Demo label="description-list-term-width 80, description-list-row-gap 4">
            <ThemeScope tokens={{ "description-list-term-width": "80px", "description-list-row-gap": "4px" }}>
              <DescriptionList class="w-[280px]">
                {file.map((f) => (
                  <Pair term={f.term} details={f.details} />
                ))}
              </DescriptionList>
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="description-list" component="DescriptionList" note="Its text size is the controls' text-control-* by size." />
    </Page>
  );
}

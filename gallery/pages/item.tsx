import { signal, Text, View } from "nsh";
import {
  Avatar,
  Badge,
  Button,
  Icon,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemFooter,
  ItemGroup,
  ItemHeader,
  ItemMedia,
  ItemTitle,
  Separator,
  Switch,
  ThemeScope,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const people = [
  { name: "Sofia Davis", email: "sofia@example.com" },
  { name: "Jackson Lee", email: "jackson@example.com" },
  { name: "Isabella Nguyen", email: "isabella@example.com" },
];

const sizes = ["xs", "sm", "md", "lg"] as const;

export function ItemPage() {
  const updates = signal(true);
  const previews = signal(false);
  return (
    <Page
      eyebrow="Components"
      title="Item"
      description="A row of a list or of a settings page: a media, a title and a description, and actions at the end. Not interactive: the controls inside work as usual."
    >
      <Demo hero class="items-stretch">
        <View class="w-full max-w-[480px] gap-4 self-center">
          <Item variant="outline">
            <ItemContent>
              <ItemTitle>
                <Text>Basic item</Text>
              </ItemTitle>
              <ItemDescription>
                <Text>A simple item with a title and a description.</Text>
              </ItemDescription>
            </ItemContent>
            <ItemActions>
              <Button variant="outline" size="sm">
                <Text>Action</Text>
              </Button>
            </ItemActions>
          </Item>
          <Item variant="outline" size="sm">
            <ItemMedia variant="icon">
              <Icon name="circle-check" />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>
                <Text>Your profile has been verified.</Text>
              </ItemTitle>
            </ItemContent>
            <ItemActions>
              <Button variant="ghost" size="sm" iconOnly icon="chevron-right" accessibilityLabel="Open profile" />
            </ItemActions>
          </Item>
        </View>
      </Demo>

      <Section title="Variants" description="default sits on the surface it is on; outline draws an edge; muted a faint fill. Every variant has the same 1-point edge, so they are one size.">
        <Demo class="items-stretch">
          <View class="w-full max-w-[560px] gap-3 self-center">
            {(["default", "outline", "muted"] as const).map((variant) => (
              <Item variant={variant}>
                <ItemContent>
                  <ItemTitle>
                    <Text>{`variant="${variant}"`}</Text>
                  </ItemTitle>
                  <ItemDescription>
                    <Text>Two-factor authentication: verify it is you with a code from your phone.</Text>
                  </ItemDescription>
                </ItemContent>
                <ItemActions>
                  <Button variant="outline" size="sm">
                    <Text>Enable</Text>
                  </Button>
                </ItemActions>
              </Item>
            ))}
          </View>
        </Demo>
      </Section>

      <Section title="Sizes" description="xs to lg change the padding, the gap, the text and the icons together. md is shadcn/ui's default, sm its sm.">
        <Demo class="items-stretch">
          <View class="w-full max-w-[480px] gap-3 self-center">
            {sizes.map((size) => (
              <Item variant="outline" size={size}>
                <ItemMedia>
                  <Icon name="settings" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>
                    <Text>{`size="${size}"`}</Text>
                  </ItemTitle>
                  <ItemDescription>
                    <Text>Padding, gap, text and icons by size.</Text>
                  </ItemDescription>
                </ItemContent>
                <ItemActions>
                  <Button variant="outline" size={size}>
                    <Text>Edit</Text>
                  </Button>
                </ItemActions>
              </Item>
            ))}
          </View>
        </Demo>
      </Section>

      <Section title="Media" description="variant icon draws an icon in a bordered square; image cuts an image to a square; default places its content as it is (an avatar). Beside a description the media sits at the top, by the title. Decorative: the title says what the item is.">
        <Demos>
          <Demo label='variant="icon"' class="items-stretch">
            <Item variant="outline">
              <ItemMedia variant="icon">
                <Icon name="download" />
              </ItemMedia>
              <ItemContent>
                <ItemTitle>
                  <Text>Report.pdf</Text>
                </ItemTitle>
                <ItemDescription>
                  <Text>2.4 MB, added yesterday</Text>
                </ItemDescription>
              </ItemContent>
            </Item>
          </Demo>
          <Demo label='variant="default", an Avatar' class="items-stretch">
            <Item variant="outline">
              <ItemMedia>
                <Avatar name="Sofia Davis" />
              </ItemMedia>
              <ItemContent>
                <ItemTitle>
                  <Text>Sofia Davis</Text>
                  <Badge variant="secondary">
                    <Text>Owner</Text>
                  </Badge>
                </ItemTitle>
                <ItemDescription>
                  <Text>sofia@example.com</Text>
                </ItemDescription>
              </ItemContent>
            </Item>
          </Demo>
          <Demo label='variant="image"' class="items-stretch">
            <Item variant="outline">
              <ItemMedia variant="image">
                <View class="size-full bg-primary" />
              </ItemMedia>
              <ItemContent>
                <ItemTitle>
                  <Text>Midnight blue</Text>
                </ItemTitle>
                <ItemDescription>
                  <Text>A cover in the theme's primary color.</Text>
                </ItemDescription>
              </ItemContent>
            </Item>
          </Demo>
        </Demos>
      </Section>

      <Section title="A list" description="ItemGroup is a column announced as a list; a Separator divides the items.">
        <Demos>
          <Demo label="People" class="items-stretch">
            <ItemGroup class="rounded-md border border-border" accessibilityLabel="People">
              {people.map((p, i) => (
                <>
                  {i > 0 ? <Separator /> : null}
                  <Item size="sm">
                    <ItemMedia>
                      <Avatar name={p.name} size="sm" />
                    </ItemMedia>
                    <ItemContent>
                      <ItemTitle>
                        <Text>{p.name}</Text>
                      </ItemTitle>
                      <ItemDescription>
                        <Text>{p.email}</Text>
                      </ItemDescription>
                    </ItemContent>
                    <ItemActions>
                      <Button variant="ghost" size="sm" iconOnly icon="ellipsis" accessibilityLabel={`More for ${p.name}`} />
                    </ItemActions>
                  </Item>
                </>
              ))}
            </ItemGroup>
          </Demo>
          <Demo label="Settings" class="items-stretch">
            <ItemGroup class="rounded-md border border-border" accessibilityLabel="Settings">
              <Item size="sm">
                <ItemMedia variant="icon">
                  <Icon name="download" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>
                    <Text>Automatic updates</Text>
                  </ItemTitle>
                  <ItemDescription>
                    <Text>Download and install updates when they are out.</Text>
                  </ItemDescription>
                </ItemContent>
                <ItemActions>
                  <Switch accessibilityLabel="Automatic updates" checked={updates()} onChange={({ checked }) => updates.set(checked)} />
                </ItemActions>
              </Item>
              <Separator />
              <Item size="sm">
                <ItemMedia variant="icon">
                  <Icon name="eye" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>
                    <Text>Show previews</Text>
                  </ItemTitle>
                  <ItemDescription>
                    <Text>Show a message's first lines in notifications.</Text>
                  </ItemDescription>
                </ItemContent>
                <ItemActions>
                  <Switch accessibilityLabel="Show previews" checked={previews()} onChange={({ checked }) => previews.set(checked)} />
                </ItemActions>
              </Item>
            </ItemGroup>
          </Demo>
        </Demos>
      </Section>

      <Section title="Header and footer" description="ItemHeader and ItemFooter take a line of their own, above and below the media, the words and the actions.">
        <Demo class="items-stretch">
          <View class="w-full max-w-[480px] self-center">
            <Item variant="outline">
              <ItemHeader>
                <Text class="text-xs text-muted-foreground">Deployment</Text>
                <Badge variant="outline">
                  <Text>Production</Text>
                </Badge>
              </ItemHeader>
              <ItemMedia variant="icon">
                <Icon name="activity" />
              </ItemMedia>
              <ItemContent>
                <ItemTitle>
                  <Text>Build 1.4.2</Text>
                </ItemTitle>
                <ItemDescription>
                  <Text>Ready in 48 seconds.</Text>
                </ItemDescription>
              </ItemContent>
              <ItemActions>
                <Button variant="outline" size="sm">
                  <Text>Logs</Text>
                </Button>
              </ItemActions>
              <ItemFooter>
                <Text class="text-xs text-muted-foreground">Deployed 2 hours ago</Text>
                <Button variant="link" size="sm">
                  <Text>Roll back</Text>
                </Button>
              </ItemFooter>
            </Item>
          </View>
        </Demo>
      </Section>

      <Section title="Scoped tokens" description="A denser list for a side panel is a few tokens in a ThemeScope around it.">
        <Demos>
          <Demo label="Default" class="items-stretch">
            <Item variant="muted">
              <ItemMedia variant="icon">
                <Icon name="user" />
              </ItemMedia>
              <ItemContent>
                <ItemTitle>
                  <Text>Account</Text>
                </ItemTitle>
                <ItemDescription>
                  <Text>Your name, email and password.</Text>
                </ItemDescription>
              </ItemContent>
            </Item>
          </Demo>
          <Demo label="item-padding-y-md 8, item-gap-md 8, item-media-size 24, item-media-icon-size 14" class="items-stretch">
            <ThemeScope
              tokens={{
                "item-padding-y-md": "8px",
                "item-gap-md": "8px",
                "item-media-size": "24px",
                "item-media-icon-size": "14px",
              }}
            >
              <Item variant="muted">
                <ItemMedia variant="icon">
                  <Icon name="user" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>
                    <Text>Account</Text>
                  </ItemTitle>
                  <ItemDescription>
                    <Text>Your name, email and password.</Text>
                  </ItemDescription>
                </ItemContent>
              </Item>
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="item" component="Item" note="Its text is foreground, or the color of the part it is in; the text sizes are the controls' (text-control-*)." />
    </Page>
  );
}

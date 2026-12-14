// The Breadcrumb page: a folder trail the links move up, levels left out
// behind an ellipsis that opens a menu of them, another separator, an icon
// for the first level, a long trail that wraps.

import { signal, Text, View } from "nsh";
import {
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Button,
  DropdownMenu,
  DropdownMenuItem,
  Icon,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const folders = ["Home", "Projects", "Website", "Assets", "Icons"];
const pathOf = (depth: number) => "/" + folders.slice(1, depth + 1).map((f) => f.toLowerCase()).join("/");

// Named apart from the library's `BreadcrumbPage`, the current page's part.
export function BreadcrumbGalleryPage() {
  return (
    <Page
      eyebrow="Components"
      title="Breadcrumb"
      description="Where the current page sits in the app's hierarchy: links to the levels above it, a chevron between them, and the page itself. A navigation landmark for screen readers."
    >
      <HeroDemo />

      <Section
        title="Collapsed"
        description="An ellipsis stands for levels left out. Inside a ghost icon Button, in a DropdownMenu's trigger, it opens a menu of them; the button names it for screen readers."
      >
        <CollapsedDemo />
      </Section>

      <Section title="Separators and icons" description="A separator takes any child in place of the chevron. An icon in a link is 14, as the text; name an icon-only link with accessibilityLabel.">
        <Demos>
          <Demo label="A slash">
            <Breadcrumb accessibilityLabel="Docs, with slashes">
              <BreadcrumbList>
                <BreadcrumbItem>
                  <BreadcrumbLink href="/">
                    <Text>Home</Text>
                  </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                  <Text>/</Text>
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                  <BreadcrumbLink href="/docs">
                    <Text>Docs</Text>
                  </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                  <Text>/</Text>
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                  <BreadcrumbPage>
                    <Text>Themes</Text>
                  </BreadcrumbPage>
                </BreadcrumbItem>
              </BreadcrumbList>
            </Breadcrumb>
          </Demo>
          <Demo label="An icon for the first level">
            <Breadcrumb accessibilityLabel="Dashboard, with an icon">
              <BreadcrumbList>
                <BreadcrumbItem>
                  <BreadcrumbLink href="/" accessibilityLabel="Dashboard">
                    <Icon name="layout-dashboard" />
                  </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                  <BreadcrumbLink href="/team">
                    <Icon name="user" />
                    <Text>Team</Text>
                  </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                  <BreadcrumbPage>
                    <Text>Settings</Text>
                  </BreadcrumbPage>
                </BreadcrumbItem>
              </BreadcrumbList>
            </Breadcrumb>
          </Demo>
        </Demos>
      </Section>

      <Section title="A long trail" description="The row wraps when it does not fit its width; the app decides which levels to leave out.">
        <Demo class="items-stretch">
          <View class="w-full max-w-[300px] self-center">
            <Breadcrumb accessibilityLabel="A long trail">
              <BreadcrumbList>
                {["Organization", "Engineering", "Platform", "Design system", "Components"].flatMap((level, i) => [
                  <BreadcrumbItem>
                    <BreadcrumbLink href={`/${i}`}>
                      <Text>{level}</Text>
                    </BreadcrumbLink>
                  </BreadcrumbItem>,
                  <BreadcrumbSeparator />,
                ])}
                <BreadcrumbItem>
                  <BreadcrumbPage>
                    <Text>Breadcrumb</Text>
                  </BreadcrumbPage>
                </BreadcrumbItem>
              </BreadcrumbList>
            </Breadcrumb>
          </View>
        </Demo>
      </Section>

      <TokensSection
        prefix="breadcrumb"
        component="Breadcrumb"
        extra={["link-cursor"]}
        note="A link's pointing hand follows link-cursor: 1 by default, 0 keeps the arrow, for a host whose links do."
      />
    </Page>
  );
}

/** A folder and its trail: a link moves up to its level. */
function HeroDemo() {
  const depth = signal(folders.length - 1);
  return (
    <Demo hero class="items-stretch">
      <View class="w-full max-w-[520px] self-center gap-4">
        <Breadcrumb accessibilityLabel="Folders">
          <BreadcrumbList>
            {folders.slice(0, depth() + 1).flatMap((folder, i) =>
                i < depth()
                  ? [
                      <BreadcrumbItem>
                        <BreadcrumbLink href={pathOf(i)} onOpen={() => depth.set(i)}>
                          <Text>{folder}</Text>
                        </BreadcrumbLink>
                      </BreadcrumbItem>,
                      <BreadcrumbSeparator />,
                    ]
                  : [
                      <BreadcrumbItem>
                        <BreadcrumbPage>
                          <Text>{folder}</Text>
                        </BreadcrumbPage>
                      </BreadcrumbItem>,
                    ],
            )}
          </BreadcrumbList>
        </Breadcrumb>
        <View class="gap-1 rounded-lg border border-border px-4 py-3">
          <Text class="text-sm font-medium text-foreground">{folders[depth()]}</Text>
          <Text class="text-xs text-muted-foreground">{pathOf(depth())}</Text>
        </View>
        <Button variant="outline" size="sm" class="self-start" onPress={() => depth.set(folders.length - 1)}>
          <Text>Back to Icons</Text>
        </Button>
      </View>
    </Demo>
  );
}

/** Home › … › Components › Breadcrumb, the levels between in a menu. */
function CollapsedDemo() {
  const opened = signal("");
  return (
    <Demo class="items-stretch">
      <View class="w-full max-w-[520px] self-center gap-3">
        <Breadcrumb accessibilityLabel="Docs">
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink href="/" onOpen={({ href }) => opened.set(href)}>
                <Text>Home</Text>
              </BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <DropdownMenu
                trigger={
                  <Button variant="ghost" size="xs" iconOnly accessibilityLabel="Show more levels">
                    <BreadcrumbEllipsis />
                  </Button>
                }
              >
                <DropdownMenuItem onSelect={() => opened.set("/docs")}>
                  <Text>Documentation</Text>
                </DropdownMenuItem>
                <DropdownMenuItem onSelect={() => opened.set("/docs/themes")}>
                  <Text>Themes</Text>
                </DropdownMenuItem>
                <DropdownMenuItem onSelect={() => opened.set("/docs/github")}>
                  <Text>GitHub</Text>
                </DropdownMenuItem>
              </DropdownMenu>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbLink href="/docs/components" onOpen={({ href }) => opened.set(href)}>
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
        <Text class="text-xs text-muted-foreground">{opened() ? `Opened ${opened()}` : "Press a link or a level in the menu."}</Text>
      </View>
    </Demo>
  );
}

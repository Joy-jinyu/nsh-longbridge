// The Alert page: variants, with and without an icon, an action, roles,
// a scoped status look.

import { Text, View } from "nsh";
import { Alert, AlertAction, AlertDescription, AlertTitle, Button, ThemeScope } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

export function AlertPage() {
  return (
    <Page
      eyebrow="Components"
      title="Alert"
      description="A notice in the page: an icon, a title, a description and an action, on a bordered surface. Two variants, one size, not interactive."
    >
      <Demo hero>
        <View class="w-full max-w-[480px] gap-4">
          <Alert icon="circle-check" role="none">
            <AlertTitle>
              <Text>Your changes have been saved</Text>
            </AlertTitle>
            <AlertDescription>
              <Text>They apply to every member of the workspace.</Text>
            </AlertDescription>
          </Alert>
          <Alert variant="destructive" icon="octagon-x" role="none">
            <AlertTitle>
              <Text>Payment failed</Text>
            </AlertTitle>
            <AlertDescription>
              <Text>Your card was declined. Update your billing details to keep your plan.</Text>
            </AlertDescription>
            <AlertAction>
              <Button size="xs" variant="outline">
                <Text>Update</Text>
              </Button>
            </AlertAction>
          </Alert>
        </View>
      </Demo>

      <Section title="Variants" description="default on the card surface; destructive for an error or a failure, its title, icon and description in the destructive color; success, warning and info as tints: the status color faint, its edge, and a shade of it for the text.">
        <Demos>
          <Demo label="default" class="items-stretch">
            <Alert icon="info" role="none">
              <AlertTitle>
                <Text>Heads up</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>You can add components to your app with the command line.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="destructive" class="items-stretch">
            <Alert variant="destructive" icon="triangle-alert" role="none">
              <AlertTitle>
                <Text>Unable to process your payment</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Please verify your billing information and try again.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="success" class="items-stretch">
            <Alert variant="success" icon="circle-check" role="none">
              <AlertTitle>
                <Text>Changes saved</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Your settings apply from the next sign-in.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="warning" class="items-stretch">
            <Alert variant="warning" icon="triangle-alert" role="none">
              <AlertTitle>
                <Text>Your trial ends in 3 days</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Choose a plan to keep your projects.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="info" class="items-stretch">
            <Alert variant="info" icon="info" role="none">
              <AlertTitle>
                <Text>Sync in progress</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Large folders can take a few minutes.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
        </Demos>
      </Section>

      <Section title="Parts" description="Each part is optional. Without an icon there is no column for it; a title alone is one line, cut with an ellipsis; a description holds paragraphs and lists.">
        <Demos>
          <Demo label="No icon" class="items-stretch">
            <Alert role="none">
              <AlertTitle>
                <Text>Scheduled maintenance</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>The service is read-only on Sunday from 02:00 to 04:00 UTC.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="A title alone, too long for one line" class="items-stretch">
            <Alert icon="info" role="none">
              <AlertTitle>
                <Text>This project is read-only because its owner archived it</Text>
              </AlertTitle>
            </Alert>
          </Demo>
          <Demo label="A description alone" class="items-stretch">
            <Alert icon="info" role="none">
              <AlertDescription>
                <Text>Only members with the Admin role can change these settings.</Text>
              </AlertDescription>
            </Alert>
          </Demo>
          <Demo label="Paragraphs and a list" class="items-stretch">
            <Alert variant="destructive" icon="octagon-x" role="none">
              <AlertTitle>
                <Text>The import stopped</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Fix these rows, then import the file again:</Text>
                <View class="gap-1 pl-2">
                  <Text>• Row 12: the date is missing</Text>
                  <Text>• Row 31: the amount is not a number</Text>
                </View>
              </AlertDescription>
            </Alert>
          </Demo>
        </Demos>
      </Section>

      <Section title="Actions" description="An action takes a column at the end, across the title and the description; the text wraps before it.">
        <Demos>
          <Demo label="A button" class="items-stretch">
            <Alert icon="info" role="none">
              <AlertTitle>
                <Text>A new version is available</Text>
              </AlertTitle>
              <AlertDescription>
                <Text>Restart to update; your work is kept.</Text>
              </AlertDescription>
              <AlertAction>
                <Button size="xs">
                  <Text>Restart</Text>
                </Button>
              </AlertAction>
            </Alert>
          </Demo>
          <Demo label="A close button" class="items-stretch">
            <Alert icon="circle-check" role="none">
              <AlertTitle>
                <Text>Invitation sent</Text>
              </AlertTitle>
              <AlertAction>
                <Button size="xs" variant="ghost" iconOnly icon="x" accessibilityLabel="Dismiss" />
              </AlertAction>
            </Alert>
          </Demo>
        </Demos>
      </Section>

      <Section title="Scoped tokens" description="Any look for one alert is a few tokens in a ThemeScope around it.">
        <Demos>
          <Demo label="alert, alert-border and alert-foreground in amber, per appearance" class="items-stretch">
            <ThemeScope
              tokens={{
                alert: "#f59e0b1a",
                "alert-border": { light: "#fcd34d", dark: "#92400e" },
                "alert-foreground": { light: "#b45309", dark: "#fbbf24" },
              }}
            >
              <Alert icon="triangle-alert" role="none">
                <AlertTitle>
                  <Text>Your trial ends in 3 days</Text>
                </AlertTitle>
                <AlertDescription>
                  <Text>Choose a plan to keep your projects.</Text>
                </AlertDescription>
              </Alert>
            </ThemeScope>
          </Demo>
          <Demo label="alert-padding-y 8, alert-radius 4" class="items-stretch">
            <ThemeScope tokens={{ "alert-padding-y": "8px", "alert-radius": "4px" }}>
              <Alert icon="info" role="none">
                <AlertTitle>
                  <Text>A denser notice</Text>
                </AlertTitle>
              </Alert>
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection
        prefix="alert"
        component="Alert"
        exclude={["alert-dialog"]}
        note="Its fill and text default to the semantic card and card-foreground; its icon takes icon-size-md and its text color."
      />
    </Page>
  );
}

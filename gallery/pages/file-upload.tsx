// The FileUpload page: a dropzone with the list of the files chosen, the
// three sizes, the tile beside thumbnails, the states, and a scoped one.

import { signal, Text, View } from "nsh";
import {
  FileUpload,
  FileUploadDescription,
  FileUploadDropzone,
  FileUploadItem,
  FileUploadList,
  FileUploadTitle,
  FileUploadTrigger,
  ThemeScope,
  type FileUploadFiles,
  type Size,
} from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["sm", "md", "lg"];

/** A file's name: a picked file's own, a dropped URL's last part. */
function names(e: FileUploadFiles): string[] {
  return [
    ...e.files.map((f) => f.name),
    ...e.tooLarge.map((f) => `${f.name} (too large)`),
    ...e.uris.map((uri) => decodeURIComponent(uri.split("/").pop() ?? uri)),
  ];
}

export function FileUploadPage() {
  return (
    <Page
      eyebrow="Components"
      title="File Upload"
      description="Files the user picks with the system's picker or drops: a dashed area or a square tile, kept to the accepted types, a count and a size, and the list of the files chosen. The app keeps the files."
    >
      <Demo hero class="items-stretch">
        <Attachments />
      </Demo>

      <Section title="Sizes" description="sm is one row, to add more once files are chosen (its description hidden); md a box; lg a tall box.">
        <Demos>
          {sizes.map((size) => (
            <Demo label={`size="${size}"`} class="items-stretch">
              <FileUpload onFiles={() => {}}>
                <FileUploadDropzone size={size}>
                  <FileUploadTitle>Drop files here or click to choose</FileUploadTitle>
                  <FileUploadDescription>Any file, up to 256 MB</FileUploadDescription>
                </FileUploadDropzone>
              </FileUpload>
            </Demo>
          ))}
        </Demos>
      </Section>

      <Section title="Tile" description="A square with a +, pressed or dropped on as the dropzone, beside the pictures already chosen; its caption counts them.">
        <Demo>
          <Photos />
        </Demo>
      </Section>

      <Section title="States" description="invalid takes a destructive edge; disabled is dimmed and takes no press or drop; loading shows a spinner, takes no press or drop and says busy. Drag files over a dropzone to see its highlight.">
        <Demos>
          <Demo label="invalid" class="items-stretch">
            <FileUpload invalid onFiles={() => {}}>
              <FileUploadDropzone>
                <FileUploadTitle>Add the signed contract</FileUploadTitle>
                <FileUploadDescription>A PDF is required</FileUploadDescription>
              </FileUploadDropzone>
            </FileUpload>
          </Demo>
          <Demo label="disabled" class="items-stretch">
            <FileUpload disabled onFiles={() => {}}>
              <FileUploadDropzone>
                <FileUploadTitle>Uploads are paused</FileUploadTitle>
                <FileUploadDescription>Try again later</FileUploadDescription>
              </FileUploadDropzone>
            </FileUpload>
          </Demo>
          <Demo label="loading" class="items-stretch">
            <FileUpload loading onFiles={() => {}}>
              <FileUploadDropzone>
                <FileUploadTitle>Uploading…</FileUploadTitle>
                <FileUploadDescription>2 of 3 files</FileUploadDescription>
              </FileUploadDropzone>
            </FileUpload>
          </Demo>
        </Demos>
      </Section>

      <Section title="Scoped tokens" description="A denser dropzone for a side panel: a few tokens in a ThemeScope around it.">
        <Demo label="file-upload-height-md 96, file-upload-padding 8, file-upload-icon-size 16" class="items-stretch">
          <ThemeScope tokens={{ "file-upload-height-md": "96px", "file-upload-padding": "8px", "file-upload-icon-size": "16px" }}>
            <FileUpload onFiles={() => {}}>
              <FileUploadDropzone>
                <FileUploadTitle>Drop a file</FileUploadTitle>
                <FileUploadDescription>Or click to choose</FileUploadDescription>
              </FileUploadDropzone>
            </FileUpload>
          </ThemeScope>
        </Demo>
      </Section>

      <TokensSection prefix="file-upload" component="FileUpload" note="The fill is none in the light appearance, input at 30% in the dark, as a field's." />
    </Page>
  );
}

/** A dropzone for documents, the files chosen under it, then one row to add more. */
function Attachments() {
  const files = signal<string[]>(["quarterly-report.pdf", "notes.txt"]);
  const opened = signal("");
  const add = (e: FileUploadFiles) => files.set([...files(), ...names(e)]);
  const remove = (name: string) => files.set(files().filter((f) => f !== name));
  return (
    <View class="w-full max-w-[480px] gap-2">
      <FileUpload
        multiple
        limit={5}
        maxSize={10 * 1024 * 1024}
        accept={[{ name: "Documents", extensions: ["pdf", "txt", "docx"] }]}
        onFiles={add}
      >
        <FileUploadDropzone size={files().length ? "sm" : "md"}>
          <FileUploadTitle>{files().length ? "Upload more" : "Drop files here or click to choose"}</FileUploadTitle>
          <FileUploadDescription>PDF, text or Word, up to 10 MB each</FileUploadDescription>
        </FileUploadDropzone>
        <FileUploadList>
          {files().map((name) => (
            <FileUploadItem
              openable
              removable
              removeAccessibilityLabel={`Remove ${name}`}
              onOpen={() => opened.set(name)}
              onRemove={() => remove(name)}
            >
              {name}
            </FileUploadItem>
          ))}
        </FileUploadList>
      </FileUpload>
      <Text class="text-xs text-muted-foreground">{opened() ? `Opened ${opened()}` : "Press a name to open it."}</Text>
    </View>
  );
}

/** Pictures chosen so far (their names, standing in for thumbnails) and the tile. */
function Photos() {
  const photos = signal<string[]>(["beach.jpg"]);
  return (
    <View class="flex-row flex-wrap gap-2">
      {photos().map((name) => (
        <View class="size-20 items-center justify-center rounded-lg bg-muted px-1">
          <Text class="truncate text-xs text-muted-foreground">{name}</Text>
        </View>
      ))}
      <FileUpload
        multiple
        limit={3 - photos().length}
        disabled={photos().length >= 3}
        accept={[{ name: "Images", extensions: ["png", "jpg", "jpeg", "heic"] }]}
        onFiles={(e) => photos.set([...photos(), ...names(e)].slice(0, 3))}
      >
        <FileUploadTrigger accessibilityLabel="Add photos">{`${photos().length}/3`}</FileUploadTrigger>
      </FileUpload>
    </View>
  );
}

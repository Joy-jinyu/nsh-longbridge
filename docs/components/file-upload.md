# FileUpload

Status: implemented. Files the user picks with the system's picker or drops: a dashed area (`FileUploadDropzone`)
or a square tile with a "+" (`FileUploadTrigger`) whose press opens the picker and which takes file drops, and a list
of the files chosen (`FileUploadList`, `FileUploadItem`). The app keeps the files: `onFiles` gives it what the user
chose, in the shape `Input`'s `onPaste` gives pasted files.

## Usage

- An attachment field in a form: a dropzone, then the list of the files chosen with a remove button each.
- A few photos beside each other: their thumbnails (the app's) and a tile with a "+" and a count ("1/3").
- "Upload more" once files are chosen: a small dropzone, one row high, under the list.
- Search terms: file upload, file input, file picker, attachment, dropzone, drop area, drag and drop files, upload
  area, choose files, browse files, add photos.

## When not to use

| Need | Use instead |
|---|---|
| A file pasted into a text field (a screenshot) | `Input`'s or `Textarea`'s `onPaste` |
| A command that opens a picker from a menu or a toolbar | A `Button` or a menu item whose press calls NSH's `pickFiles` |
| A folder to open, a path to save to | NSH's `pickPaths`, `pickSavePath` |
| How far an upload has gone | `Progress`, beside the item (the app's) |
| An empty list with a call to add files, without picking or drops | `Empty` |

## Built on

`nsh/base` has no file upload component. So there are no `nsh/base` props, events, parts or slots to compare (S3).
Each part is built on what NSH has:

- **The press**: the dropzone and the tile are `nsh/base`'s `Button` (presses, Return and Space, the disabled and
  busy states, the `button` role), as the library's `Button` is.
- **The picker**: NSH's `pick_files` (TSX `Picker.pickFiles`) with a `FilePickRequest` made of the root's options:
  `multiple` and `limit` its count, `maxSize` its `max_size`, `accept` its filters (`FileFilter`: a name and
  extensions). The names `multiple`, `limit` and `maxSize` are its (A1).
- **The drops**: NSH's file drops on the button's node (`onFileDragEnter`, `onFileDragLeave`, `onFileDrop`).
- **The payload**: `onFiles` gives `files`, `tooLarge` and `uris`, the fields of `Input`'s `onPaste` (NSH's
  `PasteEvent`), with the same types: `InputPastedFile` (`{ name, type, size, data }`) and `InputUnreadFile`
  (`{ name, type, size }`) (Decisions 2).
- **The list's remove button** is the library's `Button` (`ghost`, `xs`, `iconOnly`, the `x` icon).

The other names come from the look's vocabulary where it has them (A3): `Dropzone`, `Trigger`, `List`, `Item`,
`Title`, `Description`, as in shadcn/ui's file upload blocks.

```
FileUpload                 options, state and onFiles; a column of its parts, drawn as nothing
├─ FileUploadDropzone      a dashed area: an upload icon, its title and description; press: the picker; takes drops
│  ├─ FileUploadTitle
│  └─ FileUploadDescription   hidden at size sm
├─ FileUploadTrigger       a square tile: a "+" and a caption ("0/3"); press: the picker; takes drops
└─ FileUploadList          a column, announced as a list
   └─ FileUploadItem       a file's name (pressable with openable), a remove button with removable
```

### Implementation

- **The root gives its parts its options and state** through context: `accept`, `multiple`, `limit`, `maxSize`,
  `disabled`, `invalid`, `loading`, and where `onFiles` goes. A dropzone or a tile outside a `FileUpload` picks
  nothing (a warning in debug builds).
- **A press** (a click, a tap, Return or Space while focused) opens the system's picker with the root's options, and
  reports what the user picked once the picker closes; a cancelled pick reports nothing.
- **The picker is a capability.** An app whose `nsh.json` declares `capabilities` grants it with `"picker": true`;
  without it NSH shows no picker and only logs a warning, so a press does nothing.
- **A drop** reports what NSH's drop gives: `uris` (the `file:` URLs of local files) on the desktops, the files with
  their bytes on the web (and on macOS for a file a drag only promises, such as an image out of a browser's page).
  Web links dropped (`http:`, `https:`) are left out.
- **What a drop keeps**, the same as a pick:
  - `accept`: a dropped file is kept when its name's extension (a file's name, or the end of a URL) is one of a
    filter's, any case; with no `accept`, every one. A dropped folder has no extension: with `accept` it is left out,
    without it its URL is reported as a file's is (NSH does not say which URL is a folder).
  - `multiple` / `limit`: at most one file without `multiple`, at most `limit` with it (0: NSH's 100); files with
    bytes first, then URLs, the rest left out.
  - `maxSize`: a dropped file with bytes larger than it is reported in `tooLarge`, without its bytes. A URL has no
    size here: the app checks it when it reads the file.
  - A drop of which nothing is kept reports nothing.
- **What a pick keeps**: what the system's picker gives, capped to the count and `maxSize` again (NSH's
  `finish_files`), so every platform reports the same. A picker's filter is what it offers, not a promise (NSH): the
  picked files are not checked against `accept` again.
- **The drag-over look**: while a drag of files is over the dropzone or the tile (and it is neither `disabled` nor
  `loading`), its edge and fill turn `file-upload-dragging-border` and `file-upload-dragging`; it goes back when the
  drag leaves, the files are dropped or the part turns `disabled` or `loading`. A drag of web links alone does not
  light it (a drop of them reports nothing). Each part has its own: a drag over the tile does not light a dropzone beside
  it.
- **`disabled` and `loading`** take no press and no drop: a loading part hears a drop and reports nothing; NSH
  delivers no drop to a disabled view, so a view around it that listens to drops gets it. `disabled` dims the dropzone and the tile; `loading` does not, shows the library's spinner in place
  of the icon and says busy to screen readers.

## API

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `FileUpload` | `<FileUpload>` | `file_upload()` | The props and event below, `children`, `class`, `style` | The root: options, state, `onFiles`; a column of its parts |
| `FileUploadDropzone` | `<FileUploadDropzone>` | `file_upload_dropzone()` | The prop below, `children`, `class`, `style` | The dashed area: press to pick, drop files on it |
| `FileUploadTitle` | `<FileUploadTitle>` | `file_upload_title()` | `children`, `class`, `style` | The dropzone's title |
| `FileUploadDescription` | `<FileUploadDescription>` | `file_upload_description()` | Same | The dropzone's description; hidden at `sm` |
| `FileUploadTrigger` | `<FileUploadTrigger>` | `file_upload_trigger()` | The prop below, `children`, `class`, `style` | The square tile with a "+": press to pick, drop files on it |
| `FileUploadList` | `<FileUploadList>` | `file_upload_list()` | `children`, `class`, `style` | The files chosen, announced as a list |
| `FileUploadItem` | `<FileUploadItem>` | `file_upload_item()` | The props and events below, `children`, `class`, `style` | A file chosen |

### `FileUpload` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `accept` | `accept` | `FileUploadFilter[]` (`Vec<FileUploadFilter>`: `{ name, extensions }`) | `[]`: any file | The file types accepted: offered by the picker (shown by `name`), kept to on a drop by each file's extension ("Implementation"). `extensions` are without the dot (`"pdf"`, `".pdf"` and `"*.pdf"` also work), any case; a filter left without any (none given, or `"*"` alone) is left out |
| `multiple` | `multiple` | `boolean` | `false` | The user may choose several files at once; otherwise one |
| `limit` | `limit` | `number` | `0` | With `multiple`, at most this many at once (0: as many as NSH allows, 100) |
| `maxSize` | `max_size` | `number` \| `null` (`Option<u64>`) | `null`: NSH's limit (256 MiB) | Files larger than this many bytes are not read: `onFiles` gives them in `tooLarge`, without their bytes |
| `disabled` | `disabled` | `boolean` | `false` | No press, no drop; the dropzone and the tile are dimmed and announced as dimmed |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks failed: the dropzone and the tile take a `destructive` edge (and the `ring-invalid` ring while focused) |
| `loading` | `loading` | `boolean` | `false` | The files are being handled: no press, no drop, not dimmed; a spinner in place of the icon; announced as busy |
| `children` | `.child(..)` | elements | | A `FileUploadDropzone` or a `FileUploadTrigger`, a `FileUploadList` |

### `FileUpload` events

| TSX | Rust (`FileUploadEvent`) | Payload | When |
|---|---|---|---|
| `onFiles` | `Files(FileUploadFiles)` / `.on_files(move \|e: &FileUploadFiles\| ..)` | `{ files, tooLarge, uris }` | The user chose files: picked them, or dropped them (what was kept: "Implementation"). `files`: files with their bytes (`{ name, type, size, data }`, `InputPastedFile`); `tooLarge`: files over `maxSize`, not read (`{ name, type, size }`, `InputUnreadFile`); `uris`: `file:` URLs of local files dropped on a desktop, which gives no bytes. Not for a cancelled pick or a drop of which nothing was kept |

`FileUploadFiles`, `InputPastedFile` and `InputUnreadFile` are `#[non_exhaustive]` (api-design.md X5): read their
fields. `FileUploadFilter` is too: make one with `FileUploadFilter::new("Images", ["png", "jpg"])`.

### `FileUploadDropzone` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `size` | `size` | `"xs"` \| `"sm"` \| `"md"` \| `"lg"` (`Size`) | `"md"` | Its height: `sm` one row (to add more once files are chosen; the description hidden), `md` a box, `lg` a tall box; `xs` is drawn as `sm` (Sizes) |
| `children` | `.child(..)` | elements | | A `FileUploadTitle` and a `FileUploadDescription` |

### `FileUploadTitle`

`children` (its words: "Drop files or click to choose"), `class`, `style`.

### `FileUploadDescription`

`children` (its words: "PDF or images, up to 10 MB"), `class`, `style`. Hidden in a dropzone of size `sm` (and `xs`).

### `FileUploadTrigger` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `accessibilityLabel` | `accessibility_label` | `string` \| `null` | `null` | What screen readers call the tile's button ("Add photos, 1 of 3"), in place of its caption: the tile shows only a "+" and its caption |
| `children` | `.child(..)` | string, elements | | A caption under the "+" ("0/3"), in the description's small, muted text, one line |

### `FileUploadList`

`children` (`FileUploadItem`s), `class`, `style`. A line between two items.

### `FileUploadItem` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `openable` | `openable` | `boolean` | `false` | Its name is a press target reporting `onOpen` (to show the file); otherwise plain text. Read when the item is made |
| `removable` | `removable` | `boolean` | `false` | A remove button ("×") at its end reports `onRemove` |
| `removeAccessibilityLabel` | `remove_accessibility_label` | `string` \| `null` | `null`: "Remove" (`labels`) | What screen readers call the remove button: name the file ("Remove report.pdf") |
| `children` | `.child(..)` | string | | The file's name, cut to one line |

### `FileUploadItem` events

| TSX | Rust (`FileUploadItemEvent`) | Payload | When |
|---|---|---|---|
| `onOpen` | `Open` / `.on_open(move \|\| ..)` | — | Its name was pressed (with `openable`; a click, Return or Space): the app shows the file |
| `onRemove` | `Remove` / `.on_remove(move \|\| ..)` | — | Its remove button was pressed (with `removable`): the app takes the file out of its list |

No controlled values and no ref: the app owns the list of files and draws it.

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | The column | `class` / `style` |
| `FileUploadDropzone`, `FileUploadTrigger` | The press target (`nsh/base`'s `Button`): edge, fill, layout | Their `class` / `style` |
| `FileUploadTitle`, `FileUploadDescription`, `FileUploadList`, `FileUploadItem` | Components of their own | Their `class` / `style` |

## Variants and sizes

### Sizes

| `FileUploadDropzone` `size` | Layout | Height | Icon |
|---|---|---|---|
| `xs`, `sm` | A row: the icon beside the title; the description hidden; padding on the sides only | `file-upload-height-sm` (36, 48 on touch screens) | `icon-size-md` (16) |
| `md` | A column, centered: the icon, the title, the description | at least `file-upload-height-md` (128) | `file-upload-icon-size` (24) |
| `lg` | The same, taller | at least `file-upload-height-lg` (192) | `file-upload-icon-size` (24) |

The tile is one size, `file-upload-trigger-size` (80) square. No variants.

### Look

| Part | Look |
|---|---|
| Dropzone, tile | Edge `border-width`, dashed, `file-upload-border`; corners `file-upload-radius`; fill `file-upload`; the icon `file-upload-icon-foreground`; the icon, title and description (the tile's "+" and caption) `file-upload-content-gap` (8) apart, centered |
| Dropzone | Padding `file-upload-padding` (16); as wide as its parent |
| Tile | `file-upload-trigger-size` (80) square, no padding |
| `FileUploadTitle` | `file-upload-title-font-size` (14) on its line height, `font-weight-medium`, `file-upload-title-foreground`; in a row (`xs`, `sm`) it shrinks to the room beside the icon and is cut to one line, in a box it wraps |
| `FileUploadDescription`, the tile's caption | `file-upload-description-font-size` (12) on its line height, `file-upload-description-foreground` |
| `FileUpload` | A column, its parts `file-upload-gap` (8) apart |
| `FileUploadItem` | A row: the name (filling the row, cut to one line) and the remove button, `file-upload-item-gap` (8) apart; `file-upload-item-padding-y` (8) above and below; text `file-upload-item-font-size` (14), `file-upload-item-foreground`; a `file-upload-item-border` line under each item but the last (a generated class: `border-b last:border-b-0`) |

## States

| State | Dropzone, tile |
|---|---|
| Hover | Fill `file-upload-hover` (not while disabled, loading or dragged over) |
| Active (pressed) | Sinks to `scale-active` (none with reduced motion, disabled or loading) |
| Focus-visible | Edge `file-upload-border-focus`, a `file-upload-ring` ring (`file-upload-ring-invalid` while invalid) outside it, with a pointer |
| Dragged over | Edge `file-upload-dragging-border`, fill `file-upload-dragging`, until the drag leaves or the files are dropped |
| Invalid | Edge `file-upload-border-invalid` |
| Disabled | `opacity-disabled`; no hover, press or drop; the arrow cursor kept |
| Loading | A spinner in place of the icon; no press or drop; not dimmed; busy |

An item's pressable name underlines under the pointer, sinks to `scale-active` while pressed and takes the focus ring
with a pointer (a touch screen shows no ring, and the name has no edge to recolor); on touch screens it takes presses
up to `touch-target` (44) around its line. Its remove button has `Button`'s states.

## Pointer and touch

- The dropzone and the tile keep the arrow cursor (gpui-kit's Design Guides: the pointing hand on links only).
- A small dropzone is `control-height-touch-lg` (48) on touch screens; the larger ones and the tile are above
  `touch-target` already.
- Drops come from the desktops and the web (and iPad and Android where NSH reports them); on a phone the user picks.

## Accessibility

- **The dropzone** is a button named by its title and description (the description only where it shows). Return and
  Space open the picker, as a press does. Disabled, it is announced as dimmed; loading, as busy.
- **The tile** is a button named by `accessibilityLabel` (its caption otherwise); give it one, with the count in it
  when the caption shows one ("Add photos, 1 of 3"): the label takes the caption's place.
- The icons are decorative.
- **The list** is announced as a list. An item's pressable name is a button named by the name; its remove button is
  named by `removeAccessibilityLabel` or the translated "Remove".

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:file_upload -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `file-upload` | color | `input-background` |  |
| `file-upload-hover` | color | `light_dark(accent, input × 50%)` |  |
| `file-upload-border` | color | `input` |  |
| `file-upload-dragging` | color | `light_dark(primary × 5%, primary × 10%)` |  |
| `file-upload-dragging-border` | color | `primary` |  |
| `file-upload-border-focus` | color | `ring` |  |
| `file-upload-border-invalid` | color | `destructive` |  |
| `file-upload-ring` | color | `ring × ring-opacity` |  |
| `file-upload-ring-invalid` | color | `ring-invalid` |  |
| `file-upload-radius` | length | `radius-lg` | 10 |
| `file-upload-height-sm` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `file-upload-height-md` | length | `spacing × 32` | 128 |
| `file-upload-height-lg` | length | `spacing × 48` | 192 |
| `file-upload-padding` | length | `spacing × 4` | 16 |
| `file-upload-gap` | length | `spacing × 2` | 8 |
| `file-upload-content-gap` | length | `spacing × 2` | 8 |
| `file-upload-trigger-size` | length | `spacing × 20` | 80 |
| `file-upload-icon-size` | length | `spacing × 6` | 24 |
| `file-upload-icon-foreground` | color | `muted-foreground` |  |
| `file-upload-title-font-size` | length | `text-sm` | 14 |
| `file-upload-title-foreground` | color | `foreground` |  |
| `file-upload-description-font-size` | length | `text-xs` | 12 |
| `file-upload-description-foreground` | color | `muted-foreground` |  |
| `file-upload-item-padding-y` | length | `spacing × 2` | 8 |
| `file-upload-item-gap` | length | `spacing × 2` | 8 |
| `file-upload-item-font-size` | length | `text-sm` | 14 |
| `file-upload-item-foreground` | color | `foreground` |  |
| `file-upload-item-border` | color | `border` |  |
<!-- /tokens -->

- The fill is a field's, `input-background` (none in the light appearance, `input` at 30 % in the dark).
- The drag-over look is a form of the part, not a state suffix (tokens.md): `file-upload-dragging`,
  `file-upload-dragging-border`.
- A small dropzone's icon is `icon-size-md`, the icon of a control its height.

## Examples

```tsx
import { signal } from "nsh";
import { FileUpload, FileUploadDescription, FileUploadDropzone, FileUploadItem, FileUploadList, FileUploadTitle, FileUploadTrigger } from "nsh-longbridge";

type Chosen = { name: string; data?: Uint8Array; uri?: string };

const chosen = signal<Chosen[]>([]);

<FileUpload
  multiple
  limit={5}
  maxSize={10 * 1024 * 1024}
  accept={[{ name: "Documents", extensions: ["pdf", "docx"] }]}
  onFiles={(e) => {
    // Picked files, and files dropped on the web, come with their bytes.
    const read = e.files.map((f) => ({ name: f.name, data: f.data }));
    // Files dropped on a desktop come as `file:` URLs: the app reads them
    // itself (or uploads them from their path).
    const dropped = e.uris.map((uri) => ({ name: decodeURIComponent(uri.split("/").pop() ?? uri), uri }));
    // Files over `maxSize` were not read: tell the user.
    if (e.tooLarge.length) warn(`${e.tooLarge.length} files are over 10 MB`);
    chosen.set([...chosen(), ...read, ...dropped]);
  }}
>
  <FileUploadDropzone>
    <FileUploadTitle>Drop files or click to choose</FileUploadTitle>
    <FileUploadDescription>PDF or Word, up to 10 MB each</FileUploadDescription>
  </FileUploadDropzone>
  <FileUploadList>
    {chosen().map((file) => (
      <FileUploadItem
        removable
        removeAccessibilityLabel={`Remove ${file.name}`}
        onRemove={() => chosen.set(chosen().filter((f) => f !== file))}
      >
        {file.name}
      </FileUploadItem>
    ))}
  </FileUploadList>
</FileUpload>

// A tile beside the photos already chosen.
<FileUpload multiple limit={3} accept={[{ name: "Images", extensions: ["png", "jpg", "jpeg"] }]} onFiles={(e) => add(e)}>
  <FileUploadTrigger accessibilityLabel="Add photos">1/3</FileUploadTrigger>
</FileUpload>

// One row to add more once files are chosen; a failed check marks it.
<FileUpload invalid onFiles={(e) => add(e)}>
  <FileUploadDropzone size="sm">
    <FileUploadTitle>Upload more</FileUploadTitle>
  </FileUploadDropzone>
</FileUpload>
```

```rust
use nsh_longbridge::{
    FileUploadFiles, FileUploadFilter, file_upload, file_upload_description, file_upload_dropzone, file_upload_item,
    file_upload_list, file_upload_title,
};

let names = signal(Vec::<String>::new());
file_upload()
    .multiple(true)
    .limit(5)
    .max_size(Some(10 * 1024 * 1024))
    .accept(vec![FileUploadFilter::new("Documents", ["pdf", "docx"])])
    .on_files(move |e: &FileUploadFiles| {
        // `files` have their bytes; `uris` are files dropped on a desktop.
        names.update(|n| {
            n.extend(e.files.iter().map(|f| f.name.clone()));
            n.extend(e.uris.iter().cloned());
        });
    })
    .child(
        file_upload_dropzone()
            .child(file_upload_title().child("Drop files or click to choose"))
            .child(file_upload_description().child("PDF or Word, up to 10 MB each")),
    )
    .child(file_upload_list().child(each(
        move || names.get(),
        |name| name.clone(),
        move |name, _| {
            file_upload_item()
                .removable(true)
                .on_remove(move || {
                    let gone = name.get();
                    names.update(|n| n.retain(|x| *x != gone));
                })
                .child(move || name.get())
        },
    )))
```

## NSH gaps

1. **No per-event listener check.** NSH tells a Rust component whether any of its events has a listener
   (`Scope::has_listeners`), not which one, so `FileUploadItem` cannot show its remove button only when `onRemove` is
   given: `removable` and `openable` say it (Decisions 4).
2. **No folder test for a dropped URL.** NSH's `FileDropEvent` gives URLs and their types by name, `""` for a folder
   and for a file without an extension alike, so a dropped folder is kept or left out by its name like a file
   ("Implementation").
3. **No size for a dropped URL.** A desktop drop gives no bytes and no size: `maxSize` applies to the files a drop
   hands over (the web), not to its URLs.
4. **Drag events on `nsh/base`'s `Button`.** Its builder takes no `on_file_drop`; the parts listen on its node through
   the component listener hook, as `foundation::press` hears presses.

## Decisions

1. **One root, the options and `onFiles` on it.** The dropzone, the tile and a small "upload more" dropzone share one
   set of options and one report, wherever they are; the parts are composition (L4), as `Field`'s.
2. **`onFiles` takes `Input`'s `onPaste` shape and types** (`files`, `tooLarge`, `uris`; `InputPastedFile`,
   `InputUnreadFile`) rather than new types for the same thing: an app that handles pasted files handles chosen ones
   with the same code. Their names keep `Input`'s (renaming them would break `Input`'s API, V1); their doc comments
   say they serve both.
3. **`accept` is NSH's picker filter** (a name and extensions), not a MIME list: it is what the system's pickers show,
   and what a drop is checked against by name.
4. **`openable` and `removable`, not "when the event is given"** (NSH gaps 1): booleans named after the state (N2),
   `false` by default (D3). `openable` is read when the item is made, its name being a press target or a text.
5. **The remove button's label is the app's** (`removeAccessibilityLabel`), falling back to the library's translated
   "Remove", as `FilterChip`'s clear button.
6. **The tile's label is `accessibilityLabel`** (R3), declared to reach `nsh/base`'s `Button` (R1): it shows only a
   "+" and a caption.
7. **`size` is `foundation`'s `Size`** (T1): three heights, `xs` drawn as `sm`.
8. **The drag-over look is each part's own**, not the root's: a drag over one part lights it alone.
9. **No progress, no thumbnails.** How far an upload has gone and a picture of a file are the app's (`Progress`, an
   `Image` from the bytes), beside an item or the tile.
10. **`FileUploadItem`'s `onOpen`** is the act of opening the file the item names, as `BreadcrumbLink`'s `onOpen`
    opens its `href`; not an overlay's lifecycle (E2's `onOpen`), which an item has none of (A4).
11. **A pick is reported when the picker closes**, even if the app set `disabled` or `loading` while it was open: the
    user chose the files before that.

//! `FileUpload` and its parts: files the user picks with the system's
//! picker or drops on a dashed area (`FileUploadDropzone`) or a square tile
//! (`FileUploadTrigger`), and a list of the files chosen
//! (`FileUploadList`, `FileUploadItem`). The presses are `nsh/base`'s
//! `Button`'s; the picker is NSH's `pick_files`; the drops are NSH's file
//! drops. API: `docs/components/file-upload.md`.

use std::path::Path;

use nsh_base::button as base_button;
use nsh_core::{
    file_dialog::{FileFilter, passes},
    picker::{FilePickRequest, PickedFile, PickedStatus, finish_files},
    prelude::*,
};

use crate::{
    components::{
        button::{ButtonVariant, button},
        input::{InputPastedFile, InputUnreadFile},
        spinner,
    },
    foundation::{
        class::Classes,
        debug,
        field::INPUT_BACKGROUND,
        focus::focus_ring,
        icon::{IconName, icon_view, provide_text_color},
        labels::{self, Label},
        motion,
        press::{Reports, press_by},
        size::{Size, hit_slop},
        typography::{label_or_as_is, line_height, medium},
    },
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{
            ACCENT, BORDER, BORDER_WIDTH, CONTROL_HEIGHT_LG, CONTROL_HEIGHT_TOUCH_LG, DESTRUCTIVE,
            FOREGROUND, ICON_SIZE_MD, INPUT, MUTED_FOREGROUND, OPACITY_DISABLED, PRIMARY,
            RADIUS_LG, RADIUS_SM, RING, RING_INVALID, RING_OPACITY, SCALE_ACTIVE, TEXT_SM, TEXT_XS,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The fill of the dropzone and the tile: a field's (`input-background`).
    FILE_UPLOAD: Color = "file-upload" => |t| t.color(INPUT_BACKGROUND),
    /// The fill under the pointer: `accent`, `input` at 50 % in the dark.
    FILE_UPLOAD_HOVER: Color = "file-upload-hover" => |t| t.light_dark(t.color(ACCENT), t.color(INPUT).opacity(0.5)),
    /// The dashed edge.
    FILE_UPLOAD_BORDER: Color = "file-upload-border" => |t| t.color(INPUT),
    /// The fill while files are dragged over it: `primary` at 5 %, 10 %
    /// in the dark.
    FILE_UPLOAD_DRAGGING: Color = "file-upload-dragging" => |t| t.light_dark(t.color(PRIMARY).opacity(0.05), t.color(PRIMARY).opacity(0.1)),
    /// The edge while files are dragged over it.
    FILE_UPLOAD_DRAGGING_BORDER: Color = "file-upload-dragging-border" => |t| t.color(PRIMARY),
    /// The edge while focused from the keyboard.
    FILE_UPLOAD_BORDER_FOCUS: Color = "file-upload-border-focus" => |t| t.color(RING),
    /// The edge while `invalid`.
    FILE_UPLOAD_BORDER_INVALID: Color = "file-upload-border-invalid" => |t| t.color(DESTRUCTIVE),
    /// The focus ring.
    FILE_UPLOAD_RING: Color = "file-upload-ring" => |t| t.color(RING).opacity(t.number(RING_OPACITY)),
    /// The focus ring while `invalid`.
    FILE_UPLOAD_RING_INVALID: Color = "file-upload-ring-invalid" => |t| t.color(RING_INVALID),
    /// The corner radius of the dropzone and the tile.
    FILE_UPLOAD_RADIUS: Length = "file-upload-radius" => |t| t.length(RADIUS_LG),
    /// A small dropzone's height (one row).
    FILE_UPLOAD_HEIGHT_SM: Length = "file-upload-height-sm" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_LG), t.length(CONTROL_HEIGHT_TOUCH_LG)),
    /// A medium dropzone's least height.
    FILE_UPLOAD_HEIGHT_MD: Length = "file-upload-height-md" => |t| t.length(SPACING) * 32.0,
    /// A large dropzone's least height.
    FILE_UPLOAD_HEIGHT_LG: Length = "file-upload-height-lg" => |t| t.length(SPACING) * 48.0,
    /// The dropzone's padding (a small one's on its sides only).
    FILE_UPLOAD_PADDING: Length = "file-upload-padding" => |t| t.length(SPACING) * 4.0,
    /// The gap between the parts of a `FileUpload` (the dropzone, the list).
    FILE_UPLOAD_GAP: Length = "file-upload-gap" => |t| t.length(SPACING) * 2.0,
    /// The gap between the icon, the title and the description.
    FILE_UPLOAD_CONTENT_GAP: Length = "file-upload-content-gap" => |t| t.length(SPACING) * 2.0,
    /// The side of the tile (`FileUploadTrigger`).
    FILE_UPLOAD_TRIGGER_SIZE: Length = "file-upload-trigger-size" => |t| t.length(SPACING) * 20.0,
    /// The side of the icon of a medium or large dropzone and of the tile
    /// (a small dropzone's is `icon-size-md`).
    FILE_UPLOAD_ICON_SIZE: Length = "file-upload-icon-size" => |t| t.length(SPACING) * 6.0,
    /// The icon's color.
    FILE_UPLOAD_ICON_FOREGROUND: Color = "file-upload-icon-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The title's text size.
    FILE_UPLOAD_TITLE_FONT_SIZE: Length = "file-upload-title-font-size" => |t| t.length(TEXT_SM),
    /// The title's text.
    FILE_UPLOAD_TITLE_FOREGROUND: Color = "file-upload-title-foreground" => |t| t.color(FOREGROUND),
    /// The description's (and the tile's caption's) text size.
    FILE_UPLOAD_DESCRIPTION_FONT_SIZE: Length = "file-upload-description-font-size" => |t| t.length(TEXT_XS),
    /// The description's (and the tile's caption's) text.
    FILE_UPLOAD_DESCRIPTION_FOREGROUND: Color = "file-upload-description-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A list row's padding above and below.
    FILE_UPLOAD_ITEM_PADDING_Y: Length = "file-upload-item-padding-y" => |t| t.length(SPACING) * 2.0,
    /// The gap between a row's name and its remove button.
    FILE_UPLOAD_ITEM_GAP: Length = "file-upload-item-gap" => |t| t.length(SPACING) * 2.0,
    /// A row's text size.
    FILE_UPLOAD_ITEM_FONT_SIZE: Length = "file-upload-item-font-size" => |t| t.length(TEXT_SM),
    /// A row's text.
    FILE_UPLOAD_ITEM_FOREGROUND: Color = "file-upload-item-foreground" => |t| t.color(FOREGROUND),
    /// The line between two rows.
    FILE_UPLOAD_ITEM_BORDER: Color = "file-upload-item-border" => |t| t.color(BORDER),
}

/// A group of file types `FileUpload` accepts, as NSH's file picker
/// offers it: `{ name: "Images", extensions: ["png", "jpg"] }`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FileUploadFilter {
    /// What the picker shows for it (`"Images"`).
    pub name: String,
    /// Its file extensions, without the dot (`"png"`); any case. A filter
    /// without any is left out.
    pub extensions: Vec<String>,
}

impl FileUploadFilter {
    /// The files of `extensions` (`"pdf"`, `".pdf"` or `"*.pdf"`), shown as
    /// `name`.
    pub fn new(
        name: impl Into<String>,
        extensions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            name: name.into(),
            extensions: extensions.into_iter().map(Into::into).collect(),
        }
    }
}

/// The files the user chose (`onFiles`): picked with the system's picker
/// or dropped. The same shape as `Input`'s `onPaste` files.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FileUploadFiles {
    /// Files with their bytes: picked ones, and dropped ones where the
    /// platform hands over contents (the web).
    pub files: Vec<InputPastedFile>,
    /// Files larger than `maxSize`, not read: their name, type and size.
    pub too_large: Vec<InputUnreadFile>,
    /// `file:` URLs of local files dropped on a desktop, which gives no
    /// bytes: the app reads them itself.
    pub uris: Vec<String>,
}

impl FileUploadFiles {
    /// `picked` (read ones and too large ones) beside the dropped `uris`.
    fn new(picked: Vec<PickedFile>, uris: Vec<String>) -> Self {
        let mut out = Self {
            uris,
            ..Self::default()
        };
        for file in picked {
            match file.status {
                PickedStatus::TooLarge => out.too_large.push(InputUnreadFile {
                    name: file.name,
                    r#type: file.mime,
                    size: file.len,
                }),
                _ => out.files.push(InputPastedFile {
                    name: file.name,
                    r#type: file.mime,
                    size: file.len,
                    data: file.data.bytes().to_vec(),
                }),
            }
        }
        out
    }

    fn is_empty(&self) -> bool {
        self.files.is_empty() && self.too_large.is_empty() && self.uris.is_empty()
    }
}

/// What a `FileUpload` gives its parts: its state and its options, and
/// where the files go.
#[derive(Clone, Copy)]
struct UploadCx {
    props: FileUploadProps,
    cx: Scope<FileUploadEvent>,
}

impl UploadCx {
    /// No press and no drop: `disabled` or `loading`.
    fn idle(&self) -> bool {
        self.props.disabled.get() || self.props.loading.get()
    }

    /// The pick the root's options ask for.
    fn request(&self) -> FilePickRequest {
        let mut request = FilePickRequest::new(self.props.multiple.get(), self.props.limit.get());
        if let Some(max) = self.props.max_size.get() {
            request = request.max_size(max);
        }
        for filter in self.props.accept.get() {
            // Checked once NSH has normalized them: `"*"` or `"."` alone
            // leaves none, which would match no file.
            let filter = FileFilter::new(filter.name, filter.extensions);
            if !filter.extensions.is_empty() {
                request = request.filter(filter);
            }
        }
        request
    }

    /// Opens the system's picker and reports what the user picked; nothing
    /// when cancelled.
    fn pick(self) {
        let request = self.request();
        drop(spawn(async move {
            let picked = pick_files(request.clone()).await;
            // NSH's platforms already cap the count and leave large files
            // unread; done again so every platform (and a headless run)
            // reports the same.
            self.report(FileUploadFiles::new(
                finish_files(&request, picked),
                Vec::new(),
            ));
        }));
    }

    /// Reports a drop's files, kept to `accept`, `multiple` / `limit` and
    /// `maxSize` as a pick is.
    fn dropped(self, payload: &EventPayload) {
        let (uris, files) = match payload {
            EventPayload::FileDrop(uris) | EventPayload::FileDropAt { uris, .. } => {
                (uris.clone(), Vec::new())
            }
            EventPayload::FileContents(contents) => (contents.uris.clone(), contents.files.clone()),
            _ => return,
        };
        let request = self.request();
        let accepted = |name: &str| passes(&request.filters, Path::new(name));
        let files = files.into_iter().filter(|f| accepted(&f.name)).collect();
        let files = finish_files(&request, files);
        let room = (request.limit.max(1) as usize).saturating_sub(files.len());
        let uris = uris
            .into_iter()
            .filter(|uri| accepted(uri))
            .take(room)
            .collect();
        self.report(FileUploadFiles::new(files, uris));
    }

    fn report(&self, files: FileUploadFiles) {
        if !files.is_empty() {
            self.cx.emit(FileUploadEvent::Files(files));
        }
    }
}

/// The `FileUpload` the current part is in, if any.
fn upload() -> Option<UploadCx> {
    use_context::<Option<UploadCx>>().flatten()
}

/// The props of [`FileUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FileUploadProps {
    /// The file types accepted, offered by the picker and kept to on a
    /// drop (by each file's extension); none: any file.
    #[prop(default)]
    pub accept: Prop<Vec<FileUploadFilter>>,
    /// The user may choose several files at once; otherwise one.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// With `multiple`, at most this many files at once (0: as many as NSH
    /// allows, 100).
    #[prop(default)]
    pub limit: Prop<u32>,
    /// Files larger than this many bytes are not read: `onFiles` gives them
    /// in `tooLarge`, without their bytes. `null`: NSH's limit (256 MiB).
    pub max_size: Prop<Option<u64>>,
    /// No press, no drop; the dropzone and the tile are dimmed and screen
    /// readers say they are dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The app's checks failed: the dropzone and the tile take a
    /// `destructive` edge.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The files are being handled: no press, no drop, not dimmed; a
    /// spinner in place of the icon, and screen readers say it is busy.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Its parts: a `FileUploadDropzone` or a `FileUploadTrigger`, a
    /// `FileUploadList`, laid out in a column.
    pub children: Prop<Children>,
}

/// The events of a [`FileUpload`].
#[derive(Debug, Clone, PartialEq, Event)]
#[non_exhaustive]
pub enum FileUploadEvent {
    /// The user chose files: picked them (`files`, and `tooLarge` past
    /// `maxSize`) or dropped them (`uris` on a desktop, `files` on the
    /// web). Not when the picker was cancelled or nothing dropped was
    /// accepted.
    #[args(event)]
    Files(FileUploadFiles),
}

/// Files the user picks or drops: the options and the state of its
/// `FileUploadDropzone` and `FileUploadTrigger`, and `onFiles`. Draws
/// nothing itself: a column of its parts.
#[component]
pub fn FileUpload(props: FileUploadProps, cx: Scope<FileUploadEvent>) -> impl IntoElement {
    let t = theme();
    provide_context(Some(UploadCx { props, cx }));
    view()
        .flex_col()
        .gap(move || t.length(FILE_UPLOAD_GAP))
        .child(props.children)
}

/// What a dropzone gives its title and description: its size.
#[derive(Debug, Clone, Copy)]
struct InDropzone(Memo<Size>);

/// The look and behavior the dropzone and the tile share: `nsh/base`'s
/// `Button` whose press opens the picker, which takes file drops, dashed,
/// lit while files are dragged over it.
fn surface(
    t: Theme,
    accessibility_label: Option<Prop<Option<SharedString>>>,
) -> nsh_base::ButtonElement {
    let up = upload();
    if up.is_none() {
        debug::warn_once_when(
            || true,
            "a FileUploadDropzone or FileUploadTrigger outside a FileUpload picks nothing",
        );
    }
    let idle = move || up.is_none_or(|up| up.idle());
    let disabled = move || up.is_some_and(|up| up.props.disabled.get());
    let loading = move || up.is_some_and(|up| up.props.loading.get());
    let invalid = move || up.is_some_and(|up| up.props.invalid.get());
    // Files are dragged over it: its own, so a drag over the tile does not
    // light the dropzone beside it.
    let over = signal(false);
    let dragging = move || over.get() && !idle();
    // NSH delivers nothing to a disabled view, its drag's leave included:
    // a part made idle mid-drag would light again once it is not.
    effect(move || {
        if idle() {
            over.set(false);
        }
    });
    let edge = move || {
        if dragging() {
            t.color(FILE_UPLOAD_DRAGGING_BORDER)
        } else if invalid() {
            t.color(FILE_UPLOAD_BORDER_INVALID)
        } else {
            t.color(FILE_UPLOAD_BORDER)
        }
    };
    let fill = move || {
        if dragging() {
            t.color(FILE_UPLOAD_DRAGGING)
        } else {
            t.color(FILE_UPLOAD)
        }
    };
    let root = base_button()
        .disabled(disabled)
        .busy(loading)
        .accessibility_label(move || accessibility_label.and_then(|l| l.get()))
        .border(move || t.length(BORDER_WIDTH))
        .border_dashed()
        .border_color(edge)
        .rounded(move || t.length(FILE_UPLOAD_RADIUS))
        .bg(fill)
        .hover(move |s| {
            s.bg(move || {
                if dragging() {
                    t.color(FILE_UPLOAD_DRAGGING)
                } else if idle() {
                    t.color(FILE_UPLOAD)
                } else {
                    t.color(FILE_UPLOAD_HOVER)
                }
            })
        })
        .active(move |s| press_by(s, t, SCALE_ACTIVE, idle))
        .focus_visible(move |s| {
            focus_ring(
                s,
                t,
                move || {
                    if invalid() {
                        t.color(FILE_UPLOAD_RING_INVALID)
                    } else {
                        t.color(FILE_UPLOAD_RING)
                    }
                },
                Some(FILE_UPLOAD_BORDER_FOCUS),
            )
        })
        .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
        .cursor(Cursor::Default);
    let root = Reports::press(move |_| {
        if let Some(up) = up {
            up.pick();
        }
    })
    .listen(root, idle);
    // NSH's file drops, heard on the button's own node: `nsh/base`'s
    // `Button` takes no drop listeners of its own.
    let root = root
        .__listen(
            EventKind::FileDragEnter,
            Listener::from(move |payload: &EventPayload| {
                // Lit for files only: a drag of web links drops nothing here.
                if !idle() && offers_files(payload) {
                    over.set(true);
                }
            }),
        )
        .__listen(
            EventKind::FileDragLeave,
            Listener::from(move |_: &EventPayload| over.set(false)),
        )
        .__listen(
            EventKind::FileDrop,
            Listener::from(move |payload: &EventPayload| {
                over.set(false);
                if let Some(up) = up
                    && !up.idle()
                {
                    up.dropped(payload);
                }
            }),
        );
    motion::transition_all(root, t)
}

/// Whether a drag offers files (local ones, or contents), not only web
/// links.
fn offers_files(payload: &EventPayload) -> bool {
    match payload {
        EventPayload::FileDrop(uris) | EventPayload::FileDropAt { uris, .. } => !uris.is_empty(),
        // On entry no content is read yet: its items' types say it offers
        // some.
        EventPayload::FileContents(contents) => {
            !contents.uris.is_empty()
                || !contents.files.is_empty()
                || !contents.mime_types.is_empty()
        }
        _ => false,
    }
}

/// The upload icon, or the spinner while loading, `side` wide.
fn glyph(t: Theme, name: IconName, side: impl Fn() -> Points + Copy + 'static) -> AnyElement {
    let up = upload();
    let busy = move || up.is_some_and(|up| up.props.loading.get());
    dynamic(move || {
        if busy() {
            spinner::arc_view(t, side)
                .text_color(move || t.color(FILE_UPLOAD_ICON_FOREGROUND))
                .into_element()
        } else {
            icon_view(t, move || name, side)
                .text_color(move || t.color(FILE_UPLOAD_ICON_FOREGROUND))
                .into_element()
        }
    })
    .into_element()
}

/// The props of [`FileUploadDropzone`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadDropzoneProps {
    /// Its height: `sm` one row (to add more once files are chosen; the
    /// description hidden), `md` a box, `lg` a tall box. `xs` is drawn as
    /// `sm`.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What it says: a `FileUploadTitle` and a `FileUploadDescription`.
    pub children: Prop<Children>,
}

/// A dashed area files are dropped on; a press (a click, Return or Space)
/// opens the system's picker with its `FileUpload`'s options. An upload
/// icon (a spinner while loading) above its title and description, or
/// beside its title at `sm`. Screen readers read it as a button named by
/// its title and description.
#[component]
pub fn FileUploadDropzone(props: FileUploadDropzoneProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let size = computed(move || props.size.get());
    let row = move || matches!(size.get(), Size::Xs | Size::Sm);
    provide_context(InDropzone(size));
    provide_text_color();
    let icon_side = move || {
        if row() {
            t.length(ICON_SIZE_MD)
        } else {
            t.length(FILE_UPLOAD_ICON_SIZE)
        }
    };
    let root = surface(t, None)
        .w_full()
        .items_center()
        .justify_center()
        .gap(move || t.length(FILE_UPLOAD_CONTENT_GAP))
        .text_center()
        .text_color(move || t.color(FILE_UPLOAD_TITLE_FOREGROUND))
        .min_h(move || {
            t.length(match size.get() {
                Size::Xs | Size::Sm => FILE_UPLOAD_HEIGHT_SM,
                Size::Md => FILE_UPLOAD_HEIGHT_MD,
                Size::Lg => FILE_UPLOAD_HEIGHT_LG,
            })
        })
        .px(move || t.length(FILE_UPLOAD_PADDING))
        .py(move || {
            if row() {
                px(0.0)
            } else {
                t.length(FILE_UPLOAD_PADDING)
            }
        })
        .style_with(move |s| if row() { s.flex_row() } else { s.flex_col() });
    root.child(glyph(t, IconName::Upload, icon_side))
        .child(props.children)
}

/// The props of [`FileUploadTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadTitleProps {
    /// The title: text ("Drop files or click to choose").
    pub children: Prop<Children>,
}

/// A dropzone's title: what to do. Beside the icon of a small (`sm`)
/// dropzone it takes the room that is left and is cut to one line; in a box
/// it wraps.
#[component]
pub fn FileUploadTitle(props: FileUploadTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let size = use_context::<InDropzone>().map(|InDropzone(size)| size);
    let row = move || size.is_some_and(|s| matches!(s.get(), Size::Xs | Size::Sm));
    let font_size = move || t.length(FILE_UPLOAD_TITLE_FONT_SIZE);
    // A text keeps its natural width in a row unless it may shrink below it
    // (`min_w` 0), so a long title would push past the dashed edge.
    text("")
        .flex_shrink(1.0)
        .min_w(px(0.0))
        .number_of_lines(move || if row() { 1u32 } else { 0 })
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(medium(t))
        .text_color(move || t.color(FILE_UPLOAD_TITLE_FOREGROUND))
        .child(props.children)
}

/// The props of [`FileUploadDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadDescriptionProps {
    /// The description: text ("PDF or images, up to 10 MB").
    pub children: Prop<Children>,
}

/// A dropzone's description, under its title: smaller, muted text. Hidden
/// in a small (`sm`) dropzone.
#[component]
pub fn FileUploadDescription(
    props: FileUploadDescriptionProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let size = use_context::<InDropzone>().map(|InDropzone(size)| size);
    let hidden = move || size.is_some_and(|s| matches!(s.get(), Size::Xs | Size::Sm));
    caption(t)
        .style_when(hidden, |s| s.hidden())
        .accessibility_elements_hidden(hidden)
        .child(props.children)
}

/// The small, muted text of a description and of the tile's caption.
fn caption(t: Theme) -> Text {
    let font_size = move || t.length(FILE_UPLOAD_DESCRIPTION_FONT_SIZE);
    text("")
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .text_color(move || t.color(FILE_UPLOAD_DESCRIPTION_FOREGROUND))
}

/// The props of [`FileUploadTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadTriggerProps {
    /// What screen readers call the tile's button ("Add photos, 1 of 3"),
    /// in place of its caption: the tile shows only a "+" and its caption.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// A caption under the "+" ("0/3"); a string is drawn as the
    /// description's small, muted text.
    pub children: Prop<Children>,
}

/// A square tile with a "+" (a spinner while loading), pressed or dropped
/// on as a `FileUploadDropzone` is: beside the thumbnails of files already
/// chosen. Give it `accessibilityLabel`.
#[component]
pub fn FileUploadTrigger(props: FileUploadTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    provide_text_color();
    let side = move || t.length(FILE_UPLOAD_TRIGGER_SIZE);
    let root = surface(t, Some(props.accessibility_label))
        .flex_col()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .gap(move || t.length(FILE_UPLOAD_CONTENT_GAP))
        .w(side)
        .h(side);
    root.child(glyph(t, IconName::Plus, move || {
        t.length(FILE_UPLOAD_ICON_SIZE)
    }))
    .children_each(props.children, move |child, _| {
        label_or_as_is(child, || caption(t).number_of_lines(1u32))
    })
}

/// The props of [`FileUploadList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadListProps {
    /// Its rows: `FileUploadItem`s.
    pub children: Prop<Children>,
}

/// The files chosen: a column of `FileUploadItem`s, a line between two,
/// announced as a list.
#[component]
pub fn FileUploadList(props: FileUploadListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .flex_col()
        .w_full()
        .child(props.children)
}

/// The props of [`FileUploadItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadItemProps {
    /// Its name is a press target reporting `onOpen` (to show the file);
    /// otherwise plain text. Read when the row is made.
    #[prop(default)]
    pub openable: Prop<bool>,
    /// A remove button ("×") at its end reports `onRemove`.
    #[prop(default)]
    pub removable: Prop<bool>,
    /// What screen readers call the remove button ("Remove report.pdf").
    /// `null`: "Remove" (`labels`).
    pub remove_accessibility_label: Prop<Option<SharedString>>,
    /// The file's name: a string, cut to one line.
    pub children: Prop<Children>,
}

/// The events of a [`FileUploadItem`].
#[derive(Debug, Clone, PartialEq, Event)]
#[non_exhaustive]
pub enum FileUploadItemEvent {
    /// The name was pressed (with `openable`): the app shows the file.
    Open,
    /// The remove button was pressed (with `removable`): the app removes
    /// the file from its list.
    Remove,
}

/// A file chosen: its name, cut to one line (a press target with
/// `openable`), and a remove button with `removable`.
#[component]
pub fn FileUploadItem(
    props: FileUploadItemProps,
    cx: Scope<FileUploadItemEvent>,
) -> impl IntoElement {
    let t = theme();
    let font_size = move || t.length(FILE_UPLOAD_ITEM_FONT_SIZE);
    let openable = props.openable.get_untracked();
    debug::warn_once_when(
        move || props.openable.get() != openable,
        "FileUploadItem's openable is read when the row is made",
    );
    let name = move |child: Child| {
        label_or_as_is(child, || {
            text("")
                .number_of_lines(1u32)
                .flex_shrink(1.0)
                .min_w(px(0.0))
                .text_size(font_size)
                .line_height(move || line_height(font_size()))
        })
    };
    let name_part = if openable {
        let pressable = base_button()
            .flex_1()
            .min_w(px(0.0))
            .flex_row()
            .items_center()
            .rounded(move || t.length(RADIUS_SM))
            .hit_slop(move || hit_slop(t, line_height(font_size())))
            .hover(|s| s.underline())
            .active(move |s| press_by(s, t, SCALE_ACTIVE, || false))
            .focus_visible(move |s| focus_ring(s, t, move || t.color(FILE_UPLOAD_RING), None))
            .cursor(Cursor::Default)
            .children_each(props.children, move |child, _| name(child));
        Reports::press(move |_| cx.emit(FileUploadItemEvent::Open))
            .listen(pressable, || false)
            .into_element()
    } else {
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_row()
            .items_center()
            .children_each(props.children, move |child, _| name(child))
            .into_element()
    };
    let remove = move || {
        props.removable.get().then(|| {
            button()
                .variant(ButtonVariant::Ghost)
                .size(Size::Xs)
                .icon_only(true)
                .icon(IconName::X)
                .accessibility_label(move || {
                    Some(
                        props
                            .remove_accessibility_label
                            .get()
                            .unwrap_or_else(|| labels::text(Label::Remove)),
                    )
                })
                .on_press(move |_: &_| cx.emit(FileUploadItemEvent::Remove))
        })
    };
    view()
        .flex_row()
        .items_center()
        .gap(move || t.length(FILE_UPLOAD_ITEM_GAP))
        .py(move || t.length(FILE_UPLOAD_ITEM_PADDING_Y))
        .text_color(move || t.color(FILE_UPLOAD_ITEM_FOREGROUND))
        // Classes, so the last row drops its line (`last:`) and the app's
        // class goes over them.
        .app_class(move || {
            Some(
                Classes::new()
                    .push("border-b last:border-b-0")
                    .color("", "border", t.color(FILE_UPLOAD_ITEM_BORDER))
                    .build(),
            )
        })
        .child(name_part)
        .child(dynamic(remove))
}

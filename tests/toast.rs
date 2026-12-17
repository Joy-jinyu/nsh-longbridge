//! `Toaster` and `toast()` in a headless engine: a toast shows its title,
//! description and buttons, is an `alert` read as it shows, times out (its
//! time standing still while the keyboard focus is in it, the app is out
//! of sight or its window is not focused), answers with the button that
//! closed it, changes in place by `id`, keeps `visibleToasts` mounted;
//! `dismissToast`; the stack's place
//! and width; it shows above an open dialog, in the `Toaster`'s theme
//! scope; reduced motion skips the entrance; the remaining-time bar runs,
//! stands still while the stack is expanded, starts over by `id` and runs
//! out as the toast goes; the gaps between its icon, message and buttons;
//! test ids name a toast and its buttons; the app's words for screen
//! readers; a `ToasterOutlet` draws the stack in a modal of the app's own; a
//! dialog with `toasts={false}` leaves it below; `onDismiss` reports a
//! toast as its exit starts; the "×" shows the focus ring, and a collapsed
//! stack's back layers take no focus.

mod common;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, start};
use nsh_core::{MountItem, NodeId, Size as Viewport, prelude::*};
use nsh_longbridge::{
    DialogPlacement, ScopeTokens, ToastKind, ToastPlacement, button, dialog, dialog_content,
    dialog_title, dismiss_toast, theme_scope, toast, toaster, toaster_outlet,
};
use nsh_testing::Headless;

/// Shows what `make` shows when "Show" is pressed, writing down the
/// answers; "Dismiss" dismisses every toast.
fn app(make: fn(u32) -> nsh_longbridge::ToastBuilder, toaster_el: AnyElement) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let count = stored(0u32);
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .gap(px(8.0))
        .child(button().child("Show").on_press(move |_: &_| {
            let n = count.get() + 1;
            count.replace(n);
            let answer = make(n).show();
            spawn(async move {
                let result = answer.await;
                let entry = format!("answer:{}", result.action.as_deref().unwrap_or("none"));
                log.update(|l| l.push(entry));
            });
        }))
        .child(
            button()
                .child("Dismiss")
                .on_press(|_: &_| dismiss_toast(None)),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(toaster_el)
}

fn saved(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Event created")
        .description("Sunday at 9:00")
        .action("undo", "Undo")
        .duration(None)
}

#[component]
fn Basic() -> impl IntoElement {
    app(saved, toaster().into_element())
}

/// `toaster` under a host's tokens: where the stack is and whether toasts
/// show the "×" are the host's, set in a `ThemeScope` around the toaster.
fn hosted(tokens: ScopeTokens, toaster: impl IntoElement) -> AnyElement {
    theme_scope().tokens(tokens).child(toaster).into_element()
}

fn show(app: &mut Headless) {
    app.press("role:button[Show]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
}

#[test]
fn a_toast_shows_its_text_and_is_an_alert() {
    let mut app = start::<Basic>(true);
    assert!(!app.shows("Event created"));
    show(&mut app);
    assert!(app.shows("Event created"));
    assert!(app.shows("Sunday at 9:00"));
    assert!(
        app.screen()
            .matches("role:alert[Event created. Sunday at 9:00]")
            .unwrap(),
        "read once as it shows: title, then description"
    );
    assert!(app.screen().matches("role:button[Undo]").unwrap());
    assert!(
        !app.screen().matches("role:button[Close]").unwrap(),
        "no × by default"
    );
}

#[test]
fn its_action_closes_it_and_answers() {
    let mut app = start::<Basic>(true);
    show(&mut app);
    app.press("role:button[Undo]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Event created"));
    app.wait_for("text:log:answer:undo").unwrap();
}

#[test]
fn dismiss_toast_closes_every_toast_without_an_answer() {
    let mut app = start::<Basic>(true);
    show(&mut app);
    show(&mut app);
    app.press("role:button[Dismiss]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Event created"));
    app.wait_for("text:log:answer:none,answer:none").unwrap();
}

fn make_brief(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Copied").duration(Some(Duration::from_millis(1000)))
}

#[component]
fn Brief() -> impl IntoElement {
    app(make_brief, toaster().into_element())
}

/// It goes by itself after its time.
#[test]
fn a_toast_goes_after_its_time() {
    let mut app = start::<Brief>(true);
    show(&mut app);
    // A headless step may run the clock for up to 2 s while toasts tick.
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(!app.shows("Copied"));
    app.wait_for("text:log:answer:none").unwrap();
}

/// The first is loading; the next ones change it in place (same `id`).
fn make_upload(n: u32) -> nsh_longbridge::ToastBuilder {
    if n == 1 {
        toast("Uploading").id("upload").kind(ToastKind::Loading)
    } else {
        toast("Uploaded")
            .id("upload")
            .kind(ToastKind::Success)
            .duration(None)
    }
}

#[component]
fn Upload() -> impl IntoElement {
    app(make_upload, toaster().into_element())
}

#[test]
fn an_id_changes_a_toast_in_place() {
    let mut app = start::<Upload>(true);
    show(&mut app);
    assert!(app.shows("Uploading"));
    // Loading never times out.
    app.run_for(Duration::from_millis(6000)).unwrap();
    assert!(app.shows("Uploading"));
    show(&mut app);
    assert!(app.shows("Uploaded"));
    assert!(!app.shows("Uploading"), "one toast, changed");
}

/// The screen reader's announcements, in order.
fn announcements(app: &Headless) -> Vec<String> {
    app.screen()
        .commands()
        .iter()
        .filter_map(|(_, command)| match command {
            nsh_core::Command::Announce(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A toast changed in place by `id` stays mounted, and its new words are
/// read once; a toast shown again with the same words is not read again.
#[test]
fn a_toast_changed_in_place_reads_its_new_words() {
    let mut app = start::<Upload>(true);
    show(&mut app);
    let first = announcements(&app);
    assert!(
        first.iter().any(|a| a.starts_with("Uploading")),
        "read as it shows: {first:?}"
    );
    show(&mut app);
    let after = announcements(&app);
    let new: Vec<_> = after[first.len()..].to_vec();
    assert_eq!(new, ["Uploaded"], "{after:?}");
    show(&mut app);
    let again = announcements(&app);
    assert_eq!(again.len(), after.len(), "the same words: {again:?}");
}

/// A loading toast changed in place to another kind shows that kind's icon
/// upright: the spinner's turn goes with the spinner, rather than leaving
/// the new icon at the angle it stopped at.
#[test]
fn a_loading_toast_changed_in_place_stops_turning() {
    let mut app = start::<Upload>(true);
    let styles = common::watch_styles(&mut app);
    let turning = |app: &Headless| {
        let styles = styles.lock().unwrap();
        app.screen()
            .layout_nodes()
            .iter()
            .filter(|n| {
                styles.get(&n.id).is_some_and(|s| {
                    s.transform
                        .ops()
                        .iter()
                        .any(|op| op.kind == nsh_core::TransformKind::Rotate)
                })
            })
            .count()
    };
    show(&mut app);
    assert!(app.shows("Uploading"));
    assert_eq!(turning(&app), 1, "the spinner turns");
    show(&mut app);
    assert!(app.shows("Uploaded"));
    assert_eq!(turning(&app), 0, "the success icon is still");
}

fn make_numbered(n: u32) -> nsh_longbridge::ToastBuilder {
    toast(format!("Toast {n}")).duration(None)
}

#[component]
fn Numbered() -> impl IntoElement {
    app(make_numbered, toaster().into_element())
}

/// `visibleToasts` (3) are mounted; older ones wait.
#[test]
fn three_toasts_are_mounted_at_once() {
    let mut app = start::<Numbered>(true);
    for _ in 0..5 {
        show(&mut app);
    }
    let shown: Vec<bool> = (1..=5).map(|n| app.shows(&format!("Toast {n}"))).collect();
    assert_eq!(shown, vec![false, false, true, true, true]);
}

/// One toast drawn at a time; "Show" shows a four-second toast and, in
/// front of it, one that stays until its "OK" is pressed.
#[component]
fn Waiting() -> impl IntoElement {
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .child(button().child("Show").on_press(|_: &_| {
            toast("Waited")
                .duration(Some(Duration::from_secs(4)))
                .show();
            toast("In front").duration(None).action("ok", "OK").show();
        }))
        .child(toaster().visible_toasts(1))
}

/// A toast waiting behind the drawn ones keeps its time: it does not run
/// out unseen, and once the one in front goes it shows for its whole time.
#[test]
fn a_toast_waiting_behind_the_drawn_ones_gets_its_whole_time() {
    let mut app = start::<Waiting>(true);
    app.press("role:button[Show]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("In front"));
    assert!(!app.shows("Waited"), "one toast is drawn");
    // Longer than its time.
    app.run_for(Duration::from_secs(6)).unwrap();
    // It shows as the press closes the one in front, not before.
    let clock = app.clock().clone();
    let pressed = clock.now();
    app.press("role:button[OK]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("In front"));
    loop {
        let after = clock.now().saturating_duration_since(pressed);
        if after >= Duration::from_millis(3500) {
            break;
        }
        assert!(app.shows("Waited"), "gone {after:?} after it showed");
        app.run_for(Duration::from_millis(100)).unwrap();
    }
    app.run_for(Duration::from_secs(3)).unwrap();
    assert!(!app.shows("Waited"), "then it goes by itself");
}

/// Bottom right on a desktop: 356 wide, 24 from the window's edges.
#[test]
fn the_stack_sits_at_the_bottom_right() {
    let mut app = start::<Basic>(true);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.size.width.0, 356.0, "{alert:?}");
    assert_eq!(alert.origin.x.0 + alert.size.width.0, 800.0 - 24.0);
    assert_eq!(alert.origin.y.0 + alert.size.height.0, 600.0 - 24.0);
}

/// A host putting toasts at the top center, each with a "×".
#[component]
fn TopCenter() -> impl IntoElement {
    app(
        saved,
        hosted(
            ScopeTokens::new()
                .set("toast-placement", ToastPlacement::TopCenter as u8)
                .set("toast-close-button-visible", 1),
            toaster(),
        ),
    )
}

/// On a phone the stack spans the window less 16, at the placement's edge.
#[test]
fn on_a_phone_the_stack_spans_the_window() {
    let mut app = start::<TopCenter>(false);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.origin.x.0, 16.0, "{alert:?}");
    assert_eq!(alert.size.width.0, 800.0 - 32.0);
    assert_eq!(alert.origin.y.0, 16.0);
}

/// Top right, 72 from the top (under a 48-high bar of the app's, plus 24);
/// "Taller" moves it to 120 from the top and 64 from the right.
#[component]
fn Offset() -> impl IntoElement {
    let offset = signal(nsh_longbridge::ToastOffset {
        top: Some(72.0),
        ..Default::default()
    });
    let inner = app(
        saved,
        hosted(
            ScopeTokens::new().set("toast-placement", ToastPlacement::TopRight as u8),
            toaster().offset(move || offset.get()),
        ),
    );
    view()
        .child(inner)
        .child(button().child("Taller").on_press(move |_: &_| {
            offset.set(nsh_longbridge::ToastOffset {
                top: Some(120.0),
                right: Some(64.0),
                ..Default::default()
            });
        }))
}

/// `offset` replaces `toast-offset` (24) on the sides it gives; the others
/// keep the token. Changed while a toast shows, the stack moves.
#[test]
fn offset_sets_the_stacks_distance_from_the_sides_it_gives() {
    let mut app = start::<Offset>(true);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.origin.y.0, 72.0, "{alert:?}");
    assert_eq!(alert.origin.x.0 + alert.size.width.0, 800.0 - 24.0);
    app.press("role:button[Taller]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.origin.y.0, 120.0, "{alert:?}");
    assert_eq!(alert.origin.x.0 + alert.size.width.0, 800.0 - 64.0);
}

/// The "×" (`toast-close-button-visible` 1): at the top-end corner, inside the toast, closes
/// it, answering nothing.
#[test]
fn the_close_button_dismisses_it() {
    let mut app = start::<TopCenter>(true);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    let close = bounds(&app, "role:button[Close]");
    assert_eq!((close.size.width.0, close.size.height.0), (20.0, 20.0));
    // Inside: its end `spacing` (4) into the padding (16) past the border
    // (1); centered on the title's first line (18 high).
    let end = alert.origin.x.0 + alert.size.width.0;
    assert_eq!(
        close.origin.x.0 + close.size.width.0,
        end - 13.0,
        "top-end corner"
    );
    assert_eq!(close.origin.y.0, alert.origin.y.0 + 16.0);
    app.press("role:button[Close]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Event created"));
    app.wait_for("text:log:answer:none").unwrap();
}

/// A dialog open over the page, the toaster in a scope of its own.
#[component]
fn OverDialog() -> impl IntoElement {
    let open = signal(true);
    view()
        .child(app(
            saved,
            theme_scope()
                .tokens(ScopeTokens::new().set("toast", "#2563eb"))
                .child(toaster())
                .into_element(),
        ))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("toast", "#dc2626"))
                .child(
                    dialog()
                        .open(move || Some(open.get()))
                        .on_open_change(move |e: &nsh_longbridge::DialogEvent| {
                            if let nsh_longbridge::DialogEvent::OpenChange(next, _) = e {
                                open.set(*next);
                            }
                        })
                        .child(
                            dialog_content()
                                .child(dialog_title().child("Settings"))
                                .child(button().child("Notify").on_press(|_: &_| {
                                    toast("From the dialog").duration(None).show();
                                })),
                        ),
                ),
        )
}

/// The library's dialog (which places an outlet of its own) with a
/// `ToasterOutlet` in it as well, as a wrapper of the app's may place one
/// in whatever it opens.
#[component]
fn TwoOutletsInADialog() -> impl IntoElement {
    let open = signal(true);
    view().child(toaster()).child(when(
        move || open.get(),
        move || {
            // Taken down at once as it closes (no exit), as such a wrapper
            // may do.
            dialog()
                .open(Some(true))
                .on_open_change(move |e: &nsh_longbridge::DialogEvent| {
                    if let nsh_longbridge::DialogEvent::OpenChange(false, _) = e {
                        open.set(false);
                    }
                })
                .child(
                    dialog_content()
                        .child(dialog_title().child("Settings"))
                        .child(button().child("Notify").on_press(|_: &_| {
                            toast("From the dialog").duration(None).show();
                        })),
                )
                .child(toaster_outlet())
        },
    ))
}

/// A modal with two outlets in it, opened and closed while a toast is
/// shown, draws the stack once and moves it back to the page, without a
/// panic: a stack made for the first outlet and taken down for the second
/// in the same update was rendered after its owner was gone.
#[test]
fn a_modal_with_two_outlets_draws_the_stack_without_a_panic() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // The engine catches a component's panic and carries on, so only the
    // panic hook can see one.
    static DISPOSED: AtomicUsize = AtomicUsize::new(0);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.to_string().contains("after its owner was disposed") {
            DISPOSED.fetch_add(1, Ordering::SeqCst);
        }
        previous(info);
    }));
    let mut app = start::<TwoOutletsInADialog>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(in_dialog(&app, "From the dialog"));
    let copies = app
        .screen()
        .texts()
        .iter()
        .filter(|t| t.trim() == "From the dialog")
        .count();
    assert_eq!(copies, 1, "drawn once");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Settings"));
    assert!(app.shows("From the dialog"), "it moved back to the page");
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

/// A dialog drawing the stack while the app takes its `Toaster` down and
/// makes it again (a new scope for it, a screen of the app's rebuilt).
#[component]
fn ToasterRemade() -> impl IntoElement {
    let mounted = signal(true);
    view()
        .child(when(
            move || mounted.get(),
            || vec![toaster().into_element()],
        ))
        .child(
            dialog().open(Some(true)).child(
                dialog_content()
                    .child(dialog_title().child("Settings"))
                    .child(button().child("Notify").on_press(|_: &_| {
                        toast("From the dialog").duration(None).show();
                    }))
                    .child(
                        button()
                            .child("Remove")
                            .on_press(move |_: &_| mounted.set(false)),
                    )
                    .child(
                        button()
                            .child("Restore")
                            .on_press(move |_: &_| mounted.set(true)),
                    ),
            ),
        )
}

/// Taken down while a dialog draws its stack, the `Toaster` takes the
/// stack with it without a panic; made again, it draws the toast in the
/// dialog again.
#[test]
fn a_toaster_taken_down_under_a_dialog_takes_its_stack_without_a_panic() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // The engine catches a component's panic and carries on, so only the
    // panic hook can see one.
    static DISPOSED: AtomicUsize = AtomicUsize::new(0);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.to_string().contains("after its owner was disposed") {
            DISPOSED.fetch_add(1, Ordering::SeqCst);
        }
        previous(info);
    }));
    let mut app = start::<ToasterRemade>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(in_dialog(&app, "From the dialog"));
    app.press("role:button[Remove]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("From the dialog"), "no toaster, no stack");
    app.press("role:button[Restore]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(
        in_dialog(&app, "From the dialog"),
        "drawn in the dialog again"
    );
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

/// Whether the toast `label` is inside the dialog's modal.
fn in_dialog(app: &Headless, label: &str) -> bool {
    in_modal(app, "Settings", label)
}

/// Whether the toast `label` is inside the modal of the dialog named `name`.
fn in_modal(app: &Headless, name: &str, label: &str) -> bool {
    let Ok(modal) = app.screen().id(&format!("role:dialog[{name}]")) else {
        return false;
    };
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id(&format!("role:alert[{label}]")).unwrap();
    loop {
        if at == modal {
            return true;
        }
        match nodes.iter().find(|n| n.id == at) {
            Some(n) if n.parent != at => at = n.parent,
            _ => return false,
        }
    }
}

/// The toast box's fill: the alert's child.
fn toast_fill(
    app: &Headless,
    styles: &Arc<Mutex<Vec<(NodeId, nsh_core::ViewStyle)>>>,
    label: &str,
) -> u32 {
    let alert = app.screen().id(&format!("role:alert[{label}]")).unwrap();
    let nodes = app.screen().layout_nodes();
    let boxed = nodes.iter().find(|n| n.parent == alert).unwrap().id;
    styles
        .lock()
        .unwrap()
        .iter()
        .rev()
        .find(|(id, _)| *id == boxed)
        .map(|(_, s)| s.background_color.0)
        .unwrap()
}

fn watch(app: &mut Headless) -> Arc<Mutex<Vec<(NodeId, nsh_core::ViewStyle)>>> {
    let styles = Arc::new(Mutex::new(Vec::new()));
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().push((*id, (**style).clone()));
            }
        }
    });
    styles
}

/// A toast shown while a dialog is open is drawn in the dialog's modal,
/// once, in the `Toaster`'s scope; it stays as the dialog closes.
#[test]
fn toasts_show_above_an_open_dialog_in_the_toasters_scope() {
    let mut app = start::<OverDialog>(true);
    let styles = watch(&mut app);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Settings"));
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("From the dialog"));
    let copies = app
        .screen()
        .texts()
        .iter()
        .filter(|t| t.trim() == "From the dialog")
        .count();
    assert_eq!(copies, 1, "drawn once");
    assert!(in_dialog(&app, "From the dialog"), "drawn in the modal");
    let blue = nsh_core::Color::parse("#2563eb").unwrap().0;
    assert_eq!(toast_fill(&app, &styles, "From the dialog"), blue);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("Settings"));
    assert!(app.shows("From the dialog"), "it moved back to the page");
    assert!(!in_dialog(&app, "From the dialog"));
    assert_eq!(toast_fill(&app, &styles, "From the dialog"), blue);
}

/// A modal of the app's own (`nsh/base`'s `Dialog`, not the library's), with
/// a `ToasterOutlet`; the toaster in a scope of its own.
#[component]
fn OverOwnModal() -> impl IntoElement {
    let open = signal(true);
    view()
        .child(app(
            saved,
            theme_scope()
                .tokens(ScopeTokens::new().set("toast", "#2563eb"))
                .child(toaster())
                .into_element(),
        ))
        .child(when(
            move || open.get(),
            move || {
                vec![
                    theme_scope()
                        .tokens(ScopeTokens::new().set("toast", "#dc2626"))
                        .child(
                            nsh_base::dialog()
                                .label("Settings")
                                .on_cancel(move || open.set(false))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(text("Settings"))
                                        .child(toaster_outlet())
                                        .child(button().child("Notify").on_press(|_: &_| {
                                            toast("From the dialog").duration(None).show();
                                        })),
                                ),
                        )
                        .into_element(),
                ]
            },
        ))
}

/// A toast shown while a modal of the app's own with a `ToasterOutlet` is
/// open is drawn in that modal, once, in the `Toaster`'s scope, and moves
/// back to the page as the modal closes; the outlet takes no room.
#[test]
fn a_toaster_outlet_draws_the_stack_in_the_apps_own_modal() {
    let mut app = start::<OverOwnModal>(true);
    let styles = watch(&mut app);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Settings"));
    let title = bounds(&app, "text:Settings");
    let notify = bounds(&app, "role:button[Notify]");
    assert_eq!(
        notify.origin.y.0,
        title.origin.y.0 + title.size.height.0 + 8.0,
        "the outlet takes no room: one gap between the title and the button"
    );
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("From the dialog"));
    let copies = app
        .screen()
        .texts()
        .iter()
        .filter(|t| t.trim() == "From the dialog")
        .count();
    assert_eq!(copies, 1, "drawn once");
    assert!(in_dialog(&app, "From the dialog"), "drawn in the modal");
    let blue = nsh_core::Color::parse("#2563eb").unwrap().0;
    assert_eq!(toast_fill(&app, &styles, "From the dialog"), blue);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("Settings"));
    assert!(app.shows("From the dialog"), "it moved back to the page");
    assert!(!in_dialog(&app, "From the dialog"));
}

/// A dialog at the window's top that keeps the toasts below it
/// (`toasts(false)`), named "Search", with a "Notify" button.
fn search(open: Signal<bool>) -> impl IntoElement {
    dialog()
        .open(move || Some(open.get()))
        .toasts(false)
        .on_open_change(move |e: &nsh_longbridge::DialogEvent| {
            if let nsh_longbridge::DialogEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .child(
            dialog_content()
                .placement(DialogPlacement::Top)
                .child(dialog_title().child("Search"))
                .child(button().child("Notify").on_press(|_: &_| {
                    toast("From the search").duration(None).show();
                })),
        )
}

/// The search dialog open over the page.
#[component]
fn SearchOverPage() -> impl IntoElement {
    view().child(toaster()).child(search(signal(true)))
}

/// The search dialog opened from a "Settings" dialog, over it.
#[component]
fn SearchOverDialog() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(toaster())
        .child(
            dialog().open(|| Some(true)).child(
                dialog_content()
                    .child(dialog_title().child("Settings"))
                    .child(
                        button()
                            .child("Search")
                            .on_press(move |_: &_| open.set(true)),
                    ),
            ),
        )
        .child(search(open))
}

/// A dialog with `toasts={false}` does not draw the stack: over the page the
/// toasts stay on the page, over another dialog they stay in that one, and
/// they are drawn once.
#[test]
fn a_dialog_without_toasts_leaves_the_stack_below_it() {
    let mut app = start::<SearchOverPage>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("From the search"));
    assert!(
        !in_modal(&app, "Search", "From the search"),
        "drawn on the page, not in the search dialog"
    );
    let copies = |app: &Headless| {
        app.screen()
            .texts()
            .iter()
            .filter(|t| t.trim() == "From the search")
            .count()
    };
    assert_eq!(copies(&app), 1, "drawn once");

    let mut app = start::<SearchOverDialog>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Search]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Notify]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("From the search"));
    assert!(
        in_modal(&app, "Settings", "From the search"),
        "drawn in the dialog under the search"
    );
    assert!(!in_modal(&app, "Search", "From the search"));
    assert_eq!(copies(&app), 1, "drawn once");
}

fn make_named(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Event created")
        .description("Sunday at 9:00")
        .action("undo", "Undo")
        .cancel("keep", "Keep")
        .duration(None)
        .test_id("created")
        .action_test_id("created-undo")
        .cancel_test_id("created-keep")
        .close_test_id("created-close")
        .accessibility_label("Event created. Sunday at 9:00. Press U to undo.")
}

#[component]
fn Named() -> impl IntoElement {
    app(
        make_named,
        hosted(
            ScopeTokens::new().set("toast-close-button-visible", 1),
            toaster(),
        ),
    )
}

/// `testID` names the toast (the `alert`), `actionTestID`, `cancelTestID`
/// and `closeTestID` its buttons; `accessibilityLabel` is what is read
/// instead of the title and description, which still show.
#[test]
fn test_ids_name_a_toast_and_its_buttons_and_its_label_is_the_apps() {
    let mut app = start::<Named>(true);
    show(&mut app);
    assert!(app.shows("Event created"));
    assert!(app.shows("Sunday at 9:00"));
    let label = "Event created. Sunday at 9:00. Press U to undo.";
    let alert = app.screen().id(&format!("role:alert[{label}]")).unwrap();
    assert_eq!(app.screen().id("id:created").unwrap(), alert);
    assert!(
        !app.screen()
            .matches("role:alert[Event created. Sunday at 9:00]")
            .unwrap()
    );
    assert_eq!(
        app.screen().id("id:created-undo").unwrap(),
        app.screen().id("role:button[Undo]").unwrap()
    );
    assert_eq!(
        app.screen().id("id:created-keep").unwrap(),
        app.screen().id("role:button[Keep]").unwrap()
    );
    assert_eq!(
        app.screen().id("id:created-close").unwrap(),
        app.screen().id("role:button[Close]").unwrap()
    );
    app.press("id:created-undo").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Event created"));
    app.wait_for("text:log:answer:undo").unwrap();
}

/// With reduced motion a toast has no entrance: its first style is its
/// look.
#[test]
fn reduced_motion_skips_the_entrance() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Basic>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    let styles = watch(&mut app);
    show(&mut app);
    let alert = app
        .screen()
        .id("role:alert[Event created. Sunday at 9:00]")
        .unwrap();
    let firsts: Vec<f32> = styles
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, _)| *id == alert)
        .map(|(_, s)| s.opacity)
        .collect();
    assert!(!firsts.is_empty());
    assert!(firsts.iter().all(|o| *o == 1.0), "{firsts:?}");
}

/// Without reduced motion its first style is the starting look.
#[test]
fn a_toast_enters_from_the_edge() {
    let mut app = start::<Basic>(true);
    let styles = watch(&mut app);
    show(&mut app);
    let alert = app
        .screen()
        .id("role:alert[Event created. Sunday at 9:00]")
        .unwrap();
    let first = styles
        .lock()
        .unwrap()
        .iter()
        .find(|(id, _)| *id == alert)
        .map(|(_, s)| s.clone())
        .unwrap();
    assert!(first.opacity < 1.0, "{first:?}");
}

/// A second `Toaster` draws nothing.
#[component]
fn Two() -> impl IntoElement {
    view()
        .child(app(saved, toaster().into_element()))
        .child(toaster())
}

#[test]
fn a_second_toaster_draws_nothing() {
    let mut app = start::<Two>(true);
    show(&mut app);
    let copies = app
        .screen()
        .texts()
        .iter()
        .filter(|t| t.trim() == "Event created")
        .count();
    assert_eq!(copies, 1);
}

/// TSX gets `toast` and `dismissToast` as functions.
#[test]
fn tsx_gets_toast_and_dismiss_toast() {
    let registry = nsh_longbridge::registry();
    assert_eq!(registry.undocumented(), Vec::<String>::new());
    let ts = nsh_core::element::declarations(&registry, &[]);
    for declaration in [
        "export declare function toast(title: string, options?: ToastOptions | null): Promise<ToastResult>;",
        "export declare function dismissToast(id?: string | null): void;",
        "export type ToastKind = \"default\" | \"success\" | \"info\" | \"warning\" | \"error\" | \"loading\";",
        "export declare const Toaster: ((props: ToasterProps) => JSX.Element);",
        "export declare const ToasterOutlet: ((props: ToasterOutletProps) => JSX.Element);",
        "testID?: string | null;",
        "actionTestID?: string | null;",
        "accessibilityLabel?: string | null;",
        "renderIcon?: (value: ToastIcon) => JSX.Element;",
        "export interface ToastIcon {",
        "export interface ToastDismiss {",
        "onDismiss?: (event: ToastDismiss) => void;",
        "export interface ToastAutoClose {",
        "onAutoClose?: (event: ToastAutoClose) => void;",
        "offset?: ToastOffset;",
        "export interface ToastOffset {",
    ] {
        assert!(ts.contains(declaration), "{declaration}\n{ts}");
    }
}

fn make_layered(n: u32) -> nsh_longbridge::ToastBuilder {
    match n {
        1 => toast("Older")
            .action("undo", "Undo")
            .action_test_id("undo")
            .duration(None),
        _ => toast("Newer").duration(None),
    }
}

#[component]
fn Layered() -> impl IntoElement {
    app(make_layered, toaster().into_element())
}

/// Collapsed, a layer behind the newest hides its content (cards behind
/// the front one); the pointer on the stack spreads it out
/// and shows it.
#[test]
fn a_collapsed_stacks_back_layers_hide_their_content() {
    let mut app = start::<Layered>(true);
    show(&mut app);
    show(&mut app);
    // By its test id: behind, the layer's content is hidden from screen
    // readers, so `role:` finds none of it.
    let opacity = |app: &Headless| app.screen().view_style("id:undo").unwrap().unwrap().opacity;
    let heard = |app: &Headless| app.screen().matches("role:button[Undo]").unwrap();
    assert_eq!(opacity(&app), 0.0, "behind the newest");
    assert!(!heard(&app), "hidden from screen readers behind the newest");
    app.hover("role:alert[Newer]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert_eq!(opacity(&app), 1.0, "spread out");
    assert!(heard(&app), "spread out, screen readers reach it");
}

// The remaining-time bar.

/// The styles applied to each view, with the app's time when they were.
type Timed = Arc<Mutex<Vec<(std::time::Duration, NodeId, nsh_core::ViewStyle)>>>;

fn watch_timed(app: &mut Headless) -> Timed {
    let styles = Timed::default();
    let seen = styles.clone();
    let clock = app.clock().clone();
    let start = clock.now();
    app.observe(move |_, batch| {
        let at = clock.now().saturating_duration_since(start);
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().push((at, *id, (**style).clone()));
            }
        }
    });
    styles
}

/// The remaining-time bar of the toast `label`: the 2-high view inside
/// it.
fn timer_bar(app: &Headless, label: &str) -> Option<NodeId> {
    let alert = app.screen().id(&format!("role:alert[{label}]")).unwrap();
    let nodes = app.screen().layout_nodes();
    let inside = |mut at: NodeId| loop {
        if at == alert {
            return true;
        }
        match nodes.iter().find(|n| n.id == at) {
            Some(n) if n.parent != at => at = n.parent,
            _ => return false,
        }
    };
    nodes
        .iter()
        .find(|n| n.id != alert && n.bounds.size.height.0 == 2.0 && inside(n.id))
        .map(|n| n.id)
}

/// What the bar shows: its horizontal scale and the time its transition
/// takes, as last styled.
fn bar_look(styles: &Timed, bar: NodeId) -> (f32, f32) {
    let styles = styles.lock().unwrap();
    let (_, _, style) = styles.iter().rev().find(|(_, id, _)| *id == bar).unwrap();
    let scale = style
        .transform
        .ops()
        .iter()
        .find(|op| op.kind == nsh_core::TransformKind::ScaleX)
        .map_or(1.0, |op| op.value);
    (scale, style.transition.map_or(0.0, |t| t.duration))
}

const LONG: Duration = Duration::from_secs(20);

fn make_archived(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Archived")
        .id("archived")
        .action("undo", "Undo")
        .duration(Some(LONG))
}

#[component]
fn Archived() -> impl IntoElement {
    app(make_archived, toaster().into_element())
}

/// A toast with a button shows its remaining time: a bar along its bottom
/// edge, inside the border, shrinking to nothing at a constant pace over
/// the time left once the toast is in. Decorative: no accessible element.
#[test]
fn a_toast_with_a_button_shows_its_remaining_time() {
    let mut app = start::<Archived>(true);
    let styles = watch_timed(&mut app);
    show(&mut app);
    let bar = timer_bar(&app, "Archived").expect("a bar");
    let alert = bounds(&app, "role:alert[Archived]");
    let b = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == bar)
        .unwrap()
        .bounds;
    assert_eq!(
        b.size.width.0,
        alert.size.width.0 - 2.0,
        "inside the border"
    );
    assert_eq!(
        b.origin.y.0 + 2.0,
        alert.origin.y.0 + alert.size.height.0 - 1.0,
        "on the bottom edge, inside the border"
    );
    let (scale, ms) = bar_look(&styles, bar);
    assert_eq!(scale, 0.0, "running to nothing");
    assert!(ms > 15_000.0 && ms <= 20_000.0, "over the time left: {ms}");
    let style = styles
        .lock()
        .unwrap()
        .iter()
        .rev()
        .find(|(_, id, _)| *id == bar)
        .map(|(_, _, s)| s.clone())
        .unwrap();
    let transition = style.transition.unwrap();
    assert_eq!(
        transition.easing,
        [0.0, 0.0, 1.0, 1.0],
        "at a constant pace"
    );
    assert!(
        app.screen().matches("role:alert[Archived]").unwrap(),
        "read as before: the bar adds nothing"
    );
}

/// Expanding the stack stops the bar where the time is; collapsing it
/// runs it again over exactly what is left; the time stood still.
#[test]
fn the_bar_stands_still_while_the_stack_is_expanded() {
    let mut app = start::<Archived>(true);
    let styles = watch_timed(&mut app);
    show(&mut app);
    app.run_for(Duration::from_millis(3000)).unwrap();
    let bar = timer_bar(&app, "Archived").unwrap();
    app.hover("role:alert[Archived]").unwrap();
    let (paused, ms) = bar_look(&styles, bar);
    assert!(paused > 0.5 && paused < 0.95, "what is left: {paused}");
    assert_eq!(ms, 0.0, "stands at once");
    app.run_for(LONG + Duration::from_secs(5)).unwrap();
    assert!(app.shows("Archived"), "its time stood still");
    assert_eq!(bar_look(&styles, bar), (paused, 0.0), "the bar too");
    app.hover("role:button[Show]").unwrap();
    let (scale, ms) = bar_look(&styles, bar);
    assert_eq!(scale, 0.0);
    let left = paused * LONG.as_secs_f32() * 1000.0;
    assert!((ms - left).abs() < 1.0, "over what is left: {ms} vs {left}");
}

fn make_moved(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Moved")
        .action("undo", "Undo")
        .duration(Some(Duration::from_millis(1000)))
}

#[component]
fn Moved() -> impl IntoElement {
    app(make_moved, toaster().into_element())
}

/// A toast's button reached with Tab keeps the toast: its time stands
/// still while the keyboard focus is in the stack, and runs again once
/// the focus leaves.
#[test]
fn a_toast_stays_while_the_keyboard_focus_is_in_it() {
    let mut app = start::<Moved>(true);
    // "Show" from the keyboard, then on to the toast's "Undo".
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Moved"));
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(app.shows("Moved"), "its time stood still under the focus");
    // Back to "Dismiss": out of the stack, the time runs again.
    app.press_key("Shift+Tab").unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(!app.shows("Moved"));
    app.wait_for("text:log:answer:none").unwrap();
}

/// The time stands still while the app is out of sight (its windows
/// minimized or covered, a hidden tab), and runs again once it shows.
#[test]
fn a_toasts_time_stands_still_while_the_app_is_out_of_sight() {
    let mut app = start::<Brief>(true);
    show(&mut app);
    app.set_environment("hidden", |e| {
        e.lifecycle = nsh_core::platform::Lifecycle::Background;
    })
    .unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(app.shows("Copied"), "nobody could read it");
    app.set_environment("shown", |e| {
        e.lifecycle = nsh_core::platform::Lifecycle::Active;
    })
    .unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(!app.shows("Copied"));
    app.wait_for("text:log:answer:none").unwrap();
}

/// A one-second toast, and a second window of the app's that "Open" opens
/// in front (it takes the focus) and "Back" closes.
#[component]
fn TwoWindows() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(app(make_brief, toaster().into_element()))
        .child(button().child("Open").on_press(move |_: &_| open.set(true)))
        .child(
            nsh_core::element::desktop::window()
                .id("other")
                .default_size(size(px(300.0), px(200.0)))
                .open(move || open.get())
                .content(move || {
                    view().child(
                        button()
                            .child("Back")
                            .on_press(move |_: &_| open.set(false)),
                    )
                }),
        )
}

/// The time stands still while the `Toaster`'s window does not have the
/// focus (another window in front), and runs again once it has it back.
#[test]
fn a_toasts_time_stands_still_while_its_window_is_not_focused() {
    let mut app = start::<TwoWindows>(true);
    show(&mut app);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let focused = |app: &mut Headless, id: &str| app.window_state(id).unwrap().map(|s| s.focused);
    assert_eq!(focused(&mut app, "other"), Some(true), "in front");
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(app.shows("Copied"), "its window is not focused");
    app.press("role:button[Back]").unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert!(!app.shows("Copied"));
    app.wait_for("text:log:answer:none").unwrap();
}

/// Shown again with its `id`, a toast's bar fills again: its time starts
/// over.
#[test]
fn showing_a_toast_again_by_id_starts_its_bar_over() {
    let mut app = start::<Archived>(true);
    let styles = watch_timed(&mut app);
    show(&mut app);
    app.run_for(Duration::from_millis(3000)).unwrap();
    let bar = timer_bar(&app, "Archived").unwrap();
    app.hover("role:alert[Archived]").unwrap();
    let (before, _) = bar_look(&styles, bar);
    assert!(before < 0.95, "{before}");
    // Shown again while the stack is expanded: full, and standing still.
    app.press("role:button[Show]").unwrap();
    app.hover("role:alert[Archived]").unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    let bar = timer_bar(&app, "Archived").unwrap();
    assert_eq!(bar_look(&styles, bar).0, 1.0, "full again");
}

/// The bar runs out as the toast goes: they read the same time.
#[test]
fn the_bar_runs_out_as_the_toast_goes() {
    let mut app = start::<Archived>(true);
    let styles = watch_timed(&mut app);
    show(&mut app);
    let bar = timer_bar(&app, "Archived").unwrap();
    let alert = app.screen().id("role:alert[Archived]").unwrap();
    app.run_for(LONG + Duration::from_secs(3)).unwrap();
    assert!(!app.shows("Archived"));
    let styles = styles.lock().unwrap();
    let (started, _, run) = styles
        .iter()
        .find(|(_, id, s)| *id == bar && s.transition.is_some_and(|t| t.duration > 1000.0))
        .unwrap();
    let ends = *started + Duration::from_secs_f32(run.transition.unwrap().duration / 1000.0);
    let (gone, _, _) = styles
        .iter()
        .find(|(at, id, s)| *id == alert && *at > *started && s.opacity < 1.0)
        .unwrap();
    let off = gone.as_secs_f32() - ends.as_secs_f32();
    assert!(
        off.abs() <= 0.1,
        "the toast went {off} s after the bar ran out"
    );
}

fn make_mixed(n: u32) -> nsh_longbridge::ToastBuilder {
    let long = Some(LONG);
    match n {
        1 => toast("Copied").duration(long),
        2 => toast("Pinned").timer(true).duration(long),
        3 => toast("Moved")
            .action("undo", "Undo")
            .timer(false)
            .duration(long),
        4 => toast("Syncing")
            .kind(ToastKind::Loading)
            .action("stop", "Stop"),
        5 => toast("Kept").action("undo", "Undo").duration(None),
        _ => toast("Sent").cancel("open", "Open").duration(long),
    }
}

#[component]
fn Mixed() -> impl IntoElement {
    app(make_mixed, toaster().visible_toasts(6).into_element())
}

/// No bar on a plain message, a loading toast or one that stays until
/// dismissed; `timer` forces it on or off; a cancel counts as a button.
#[test]
fn which_toasts_show_the_bar() {
    let mut app = start::<Mixed>(true);
    for _ in 0..6 {
        show(&mut app);
    }
    // Spread out, every layer's content shows.
    app.hover("role:alert[Sent]").unwrap();
    let shown: Vec<(&str, bool)> = ["Copied", "Pinned", "Moved", "Syncing", "Kept", "Sent"]
        .into_iter()
        .map(|label| (label, timer_bar(&app, label).is_some()))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("Copied", false),
            ("Pinned", true),
            ("Moved", false),
            ("Syncing", false),
            ("Kept", false),
            ("Sent", true),
        ]
    );
}

#[component]
fn NoTimers() -> impl IntoElement {
    app(make_archived, toaster().timer(Some(false)).into_element())
}

/// The `Toaster`'s `timer: false` turns the bars off.
#[test]
fn the_toaster_turns_the_bars_off() {
    let mut app = start::<NoTimers>(true);
    show(&mut app);
    assert!(app.shows("Archived"));
    assert!(timer_bar(&app, "Archived").is_none());
}

/// With reduced motion there is no bar; the time is unchanged.
#[test]
fn reduced_motion_shows_no_bar() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Archived>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    show(&mut app);
    assert!(app.shows("Archived"));
    assert!(timer_bar(&app, "Archived").is_none());
}

#[component]
fn TopArchived() -> impl IntoElement {
    app(
        make_archived,
        hosted(
            ScopeTokens::new().set("toast-placement", ToastPlacement::TopRight as u8),
            toaster(),
        ),
    )
}

/// At the top, the bar is on the toast's top edge.
#[test]
fn at_the_top_the_bar_is_on_the_top_edge() {
    let mut app = start::<TopArchived>(true);
    show(&mut app);
    let bar = timer_bar(&app, "Archived").unwrap();
    let alert = bounds(&app, "role:alert[Archived]");
    let b = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == bar)
        .unwrap()
        .bounds;
    assert_eq!(b.origin.y.0, alert.origin.y.0 + 1.0);
}

fn make_failed(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Upload failed")
        .description("The file is too large")
        .kind(ToastKind::Error)
        .cancel("later", "Later")
        .action("retry", "Retry")
        .duration(None)
}

#[component]
fn Failed() -> impl IntoElement {
    app(make_failed, toaster().into_element())
}

/// The start and end of `node`, across and down.
fn spans(app: &Headless, node: NodeId) -> ((f32, f32), (f32, f32)) {
    let b = bounds(app, &format!("view:{node}"));
    (
        (b.origin.x.0, (b.origin.x + b.size.width).0),
        (b.origin.y.0, (b.origin.y + b.size.height).0),
    )
}

/// The icon, the message and the buttons are three groups `toast-gap`
/// (12) apart; the title and the description, parts of one message, 4; the
/// two buttons, closely related, 8.
#[test]
fn the_icon_message_and_buttons_are_spaced_on_the_scale() {
    let mut app = start::<Failed>(true);
    show(&mut app);
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let parent = |id: NodeId| nodes.iter().find(|n| n.id == id).unwrap().parent;
    let title = screen.id("text:Upload failed").unwrap();
    let description = screen.id("text:The file is too large").unwrap();
    let message = parent(title);
    let toast = parent(message);
    let parts: Vec<NodeId> = nodes
        .iter()
        .filter(|n| n.parent == toast)
        .map(|n| n.id)
        .collect();
    let at = parts.iter().position(|&p| p == message).unwrap();
    let (icon, buttons) = (parts[at - 1], parts[at + 1]);
    assert_eq!(
        spans(&app, icon).0.1 - spans(&app, icon).0.0,
        16.0,
        "the icon"
    );
    let later = screen.id("role:button[Later]").unwrap();
    let retry = screen.id("role:button[Retry]").unwrap();
    assert_eq!(parent(later), buttons);
    let (icon, message, buttons) = (
        spans(&app, icon),
        spans(&app, message),
        spans(&app, buttons),
    );
    assert_eq!(message.0.0 - icon.0.1, 12.0, "icon to message");
    assert_eq!(buttons.0.0 - message.0.1, 12.0, "message to buttons");
    assert_eq!(
        spans(&app, description).1.0 - spans(&app, title).1.1,
        4.0,
        "title to description"
    );
    assert_eq!(
        spans(&app, retry).0.0 - spans(&app, later).0.1,
        8.0,
        "between the buttons"
    );
}

/// Two errors, then a loading toast changed in place to a success.
fn make_iconed(n: u32) -> nsh_longbridge::ToastBuilder {
    match n {
        1 | 2 => toast(format!("Failed {n}"))
            .kind(ToastKind::Error)
            .duration(None),
        3 => toast("Uploading").id("upload").kind(ToastKind::Loading),
        _ => toast("Uploaded")
            .id("upload")
            .kind(ToastKind::Success)
            .duration(None),
    }
}

#[component]
fn Iconed() -> impl IntoElement {
    app(
        make_iconed,
        toaster()
            .render_icon(|icon: &nsh_longbridge::ToastIcon| {
                text(format!("icon:{:?}", icon.kind)).text_size(px(4.0))
            })
            .into_element(),
    )
}

/// `renderIcon` draws each kind's icon in a box of the library's icon's
/// size, for every toast of the kind at once and again when a toast
/// changes kind in place; a loading toast keeps the spinner.
#[test]
fn render_icon_draws_the_apps_icon_for_each_kind() {
    let mut app = start::<Iconed>(true);
    show(&mut app);
    show(&mut app);
    let errors = app
        .screen()
        .texts()
        .into_iter()
        .filter(|t| *t == "icon:Error")
        .count();
    assert_eq!(errors, 2, "each error toast has its own icon");
    show(&mut app);
    assert!(app.shows("Uploading"));
    assert!(!app.shows("icon:Loading"), "the spinner stays");
    show(&mut app);
    assert!(app.shows("Uploaded"));
    assert!(app.shows("icon:Success"), "the new kind's icon");
    // In the library's icon's place: the title starts where it does after
    // the library's icon (border 1, padding 16, icon 16, gap 12).
    let toast = bounds(&app, "role:alert[Uploaded]");
    let title = bounds(&app, "text:Uploaded");
    assert_eq!(f32::from(title.origin.x - toast.origin.x), 45.0);
}

/// TSX passes `renderIcon` a function of `{ kind }`.
#[test]
fn tsx_draws_the_apps_icon() {
    let mut app = common::start_tsx("tests/tsx/toast_render_icon.tsx", true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Failed"));
    assert!(app.shows("icon:error"));
}

/// Writes `Toaster`'s `onDismiss` and the answers in the order they come.
/// "Show" shows an "Undo" toast that stays, "Brief" one that goes after a
/// second, "Dismiss" dismisses every toast.
#[component]
fn Dismissing() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let write = move |entry: String| log.update(|l| l.push(entry));
    let shown = move |builder: nsh_longbridge::ToastBuilder| {
        let answer = builder.show();
        spawn(async move {
            let result = answer.await;
            write(format!(
                "answer:{}",
                result.action.as_deref().unwrap_or("none")
            ));
        });
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .gap(px(8.0))
        .child(button().child("Show").on_press(move |_: &_| {
            shown(
                toast("Archived")
                    .id("archived")
                    .action("undo", "Undo")
                    .duration(None),
            );
        }))
        .child(button().child("Brief").on_press(move |_: &_| {
            shown(
                toast("Copied")
                    .id("copied")
                    .duration(Some(Duration::from_millis(1000))),
            );
        }))
        .child(
            button()
                .child("Dismiss")
                .on_press(|_: &_| dismiss_toast(None)),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(
            toaster()
                .on_dismiss(move |e: &nsh_longbridge::ToastDismiss| {
                    write(format!(
                        "dismiss:{}:{}",
                        e.id,
                        e.action.as_deref().unwrap_or("none")
                    ));
                })
                .on_auto_close(move |e: &nsh_longbridge::ToastAutoClose| {
                    write(format!("autoclose:{}", e.id));
                })
                .into_element(),
        )
}

/// A button's press is reported the moment it is pressed, with the
/// button's `id`, while the toast is still on its way out; the answer
/// comes once it is gone.
#[test]
fn on_dismiss_reports_the_pressed_button_as_the_exit_starts() {
    let mut app = start::<Dismissing>(true);
    show(&mut app);
    app.press("role:button[Undo]").unwrap();
    assert!(
        app.shows("log:dismiss:archived:undo"),
        "{:?}",
        app.screen().texts()
    );
    assert!(app.shows("Archived"), "still on its way out");
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Archived"));
    app.wait_for("text:log:dismiss:archived:undo,answer:undo")
        .unwrap();
}

/// A toast whose time runs out is reported by `onAutoClose`, not
/// `onDismiss`, before its answer; every toast `dismissToast` closes is
/// reported once by `onDismiss`, without a button.
#[test]
fn on_auto_close_reports_a_timeout_and_on_dismiss_dismiss_toast() {
    let mut app = start::<Dismissing>(true);
    app.press("role:button[Brief]").unwrap();
    app.run_for(Duration::from_millis(3000)).unwrap();
    app.wait_for("text:log:autoclose:copied,answer:none")
        .unwrap();
    show(&mut app);
    app.press("role:button[Brief]").unwrap();
    app.press("role:button[Dismiss]").unwrap();
    // Pressed again while going, nothing more is reported.
    app.press("role:button[Dismiss]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    let log = app
        .screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("log:"))
        .unwrap();
    assert_eq!(log.matches("dismiss:").count(), 2, "{log}");
    assert_eq!(log.matches("autoclose:").count(), 1, "{log}");
    assert!(log.contains("dismiss:archived:none"), "{log}");
    assert!(log.contains("dismiss:copied:none"), "{log}");
}

/// TSX gets `onDismiss({ id, action })`.
#[test]
fn tsx_hears_on_dismiss() {
    let mut app = common::start_tsx("tests/tsx/toast_on_dismiss.tsx", true);
    app.run_for(Duration::from_millis(500)).unwrap();
    app.press("role:button[Undo]").unwrap();
    app.wait_for("text:log:archived:undo").unwrap();
}

/// TSX's `dismissToast` closes a toast from a press, a timer and an
/// effect: it runs with the UI, where the toasts are, not in the JS call;
/// and after a `toast()` called just before it, which shows its toast.
#[test]
fn tsx_dismisses_from_a_press_a_timer_and_an_effect() {
    let mut app = common::start_tsx("tests/tsx/toast_dismiss.tsx", true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("pressed"), "{:?}", app.screen().texts());
    app.press("role:button[Dismiss]").unwrap();
    app.wait_for("text:gone:pressed:null").unwrap();
    // Closing one `id` leaves the others (the timer's may have run by now).
    assert!(app.shows("gone:watched:no"), "{:?}", app.screen().texts());
    app.run_for(Duration::from_millis(1000)).unwrap();
    app.wait_for("text:gone:timed:null").unwrap();
    assert!(app.shows("gone:watched:no"), "{:?}", app.screen().texts());
    app.press("role:button[Close]").unwrap();
    app.wait_for("text:gone:watched:null").unwrap();
    assert!(app.shows("gone:other:no"), "{:?}", app.screen().texts());
    // Right after `toast()` in the same handler: the close comes after the
    // show, by its `id` and with none (which takes the others too).
    app.press("role:button[Again]").unwrap();
    app.wait_for("text:gone:again:null").unwrap();
    assert!(app.shows("gone:other:no"), "{:?}", app.screen().texts());
    app.press("role:button[All]").unwrap();
    app.wait_for("text:gone:last:null").unwrap();
    app.wait_for("text:gone:other:null").unwrap();
}

/// The "×" reached with Tab shows the focus ring (`ring-width`, 3,
/// outside it), as the dialog's.
#[test]
fn the_close_button_shows_the_focus_ring() {
    let mut app = start::<TopCenter>(true);
    let styles = Arc::new(Mutex::new(Vec::<(NodeId, nsh_core::ViewStyle)>::new()));
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().push((*id, (**style).clone()));
            }
        }
    });
    show(&mut app);
    let close = app.screen().id("role:button[Close]").unwrap();
    let ring = |styles: &Arc<Mutex<Vec<(NodeId, nsh_core::ViewStyle)>>>| {
        let styles = styles.lock().unwrap();
        let (_, style) = styles.iter().rev().find(|(id, _)| *id == close).unwrap();
        style
            .effects
            .as_ref()
            .and_then(|e| e.box_shadows.iter().find(|s| !s.inset && s.blur.0 == 0.0))
            .map(|s| s.spread.0)
    };
    assert_eq!(ring(&styles), None, "at rest");
    // Tab: "Show", "Dismiss", the toast's "Undo", its "×".
    for _ in 0..4 {
        app.press_key("Tab").unwrap();
    }
    assert_eq!(ring(&styles), Some(3.0), "focused from the keyboard");
}

/// Collapsed, a layer behind the newest is out of the Tab order: Tab
/// does not stop on its unseen "Undo", so Return cannot press it.
#[test]
fn a_collapsed_stacks_back_layers_take_no_focus() {
    let mut app = start::<Layered>(true);
    show(&mut app);
    show(&mut app);
    // Tab: "Show", "Dismiss", then past the stack (the newest has no
    // button; the older one's "Undo" is behind it).
    for _ in 0..3 {
        app.press_key("Tab").unwrap();
    }
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Older"), "{:?}", app.screen().texts());
    assert!(!app.shows("log:answer:undo"), "{:?}", app.screen().texts());
}

/// A toaster whose `closeButton` is left out, in a scope putting toasts at
/// the top center with a "×" shown on hover.
#[component]
fn HostTop() -> impl IntoElement {
    app(
        saved,
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("toast-placement", 1)
                    .set("toast-close-button-visible", 2),
            )
            .child(toaster())
            .into_element(),
    )
}

/// The same scope around a toaster with `closeButton={false}`.
#[component]
fn HostNoClose() -> impl IntoElement {
    app(
        saved,
        hosted(
            ScopeTokens::new()
                .set("toast-placement", 1)
                .set("toast-close-button-visible", 2),
            toaster().close_button(false),
        ),
    )
}

/// `toast-placement` 1 puts a toaster's stack at the top center;
/// `toast-close-button-visible` 2 shows the "×" only while the pointer is
/// on the toast.
#[test]
fn a_toasters_placement_and_close_button_follow_the_hosts_tokens() {
    let (mut app, styles) = common::start_styled::<HostTop>(true);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.origin.y.0, 24.0, "at the top: {alert:?}");
    let middle = alert.origin.x.0 + alert.size.width.0 / 2.0;
    assert!((middle - 400.0).abs() < 0.5, "centered: {alert:?}");
    let close = "role:button[Close]";
    assert_eq!(common::style(&app, &styles, close).opacity, 0.0, "hidden");
    app.hover("text:Sunday at 9:00").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::style(&app, &styles, close).opacity, 1.0, "shown");
}

/// A toaster's `closeButton={false}` takes away the "×" the host shows;
/// the stack stays where the host puts it.
#[test]
fn a_toasters_close_button_false_wins_over_the_hosts_token() {
    let mut app = start::<HostNoClose>(true);
    show(&mut app);
    let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
    assert_eq!(alert.origin.y.0, 24.0, "at the top: {alert:?}");
    assert!(!app.screen().matches("role:button[Close]").unwrap());
}

/// Two toasts under a host that shows the "×": the first takes its own
/// away (`closeButton: false`), the second leaves it to the host.
fn make_own_close(n: u32) -> nsh_longbridge::ToastBuilder {
    let t = toast(if n == 1 { "Plain" } else { "Closable" }).duration(None);
    if n == 1 { t.close_button(false) } else { t }
}

#[component]
fn HostCloses() -> impl IntoElement {
    app(
        make_own_close,
        hosted(
            ScopeTokens::new().set("toast-close-button-visible", 1),
            toaster().visible_toasts(1),
        ),
    )
}

/// A toast's own `closeButton: false` takes the host's "×" away; one that
/// leaves it out follows the host.
#[test]
fn a_toasts_own_close_button_false_wins_over_the_hosts_token() {
    let mut app = start::<HostCloses>(true);
    show(&mut app);
    assert!(app.shows("Plain"));
    assert!(!app.screen().matches("role:button[Close]").unwrap());
    app.press("role:button[Dismiss]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    show(&mut app);
    assert!(app.shows("Closable"));
    assert!(app.screen().matches("role:button[Close]").unwrap());
}

fn make_forced(_: u32) -> nsh_longbridge::ToastBuilder {
    toast("Forced").close_button(true).duration(None)
}

/// `closeButton` `true` on a toast and on its toaster, under the default
/// `toast-close-button-visible` (0).
#[component]
fn Forced() -> impl IntoElement {
    app(make_forced, toaster().close_button(true).into_element())
}

/// Neither a toast nor its toaster adds a "×" the host leaves out: `true`
/// leaves it to the token.
#[test]
fn a_close_button_the_host_leaves_out_cannot_be_forced_in() {
    let mut app = start::<Forced>(true);
    show(&mut app);
    assert!(app.shows("Forced"));
    assert!(!app.screen().matches("role:button[Close]").unwrap());
}

/// Without a pointer, `toast-close-button-visible` 2 shows the "×" all the time.
#[test]
fn on_a_touch_screen_a_close_button_shown_on_hover_is_always_shown() {
    let (mut app, styles) = common::start_styled::<HostTop>(false);
    show(&mut app);
    let close = "role:button[Close]";
    assert_eq!(common::style(&app, &styles, close).opacity, 1.0);
}

macro_rules! placed {
    ($($name:ident = $value:literal),*) => {$(
        /// A toaster left to a scope's `toast-placement`.
        #[component]
        fn $name() -> impl IntoElement {
            app(
                saved,
                hosted(ScopeTokens::new().set("toast-placement", $value), toaster()),
            )
        }
    )*};
}

placed!(
    PlacedTL = 0,
    PlacedTR = 2,
    PlacedBL = 3,
    PlacedBC = 4,
    PlacedBR = 5
);

/// Every `toast-placement` value puts the stack at its corner or edge,
/// `toast-offset` (24) in from the window's edges.
#[test]
fn every_toast_placement_puts_the_stack_where_it_says() {
    type Start = fn(bool) -> Headless;
    // (start, at the top, horizontal: -1 left, 0 center, 1 right)
    let cases: [(&str, Start, bool, i8); 5] = [
        ("TopLeft", start::<PlacedTL>, true, -1),
        ("TopRight", start::<PlacedTR>, true, 1),
        ("BottomLeft", start::<PlacedBL>, false, -1),
        ("BottomCenter", start::<PlacedBC>, false, 0),
        ("BottomRight", start::<PlacedBR>, false, 1),
    ];
    for (name, start, top, x) in cases {
        let mut app = start(true);
        show(&mut app);
        let alert = bounds(&app, "role:alert[Event created. Sunday at 9:00]");
        let (left, right) = (alert.origin.x.0, alert.origin.x.0 + alert.size.width.0);
        let bottom = alert.origin.y.0 + alert.size.height.0;
        if top {
            assert_eq!(alert.origin.y.0, 24.0, "{name}: {alert:?}");
        } else {
            assert_eq!(bottom, 600.0 - 24.0, "{name}: {alert:?}");
        }
        match x {
            -1 => assert_eq!(left, 24.0, "{name}: {alert:?}"),
            1 => assert_eq!(right, 800.0 - 24.0, "{name}: {alert:?}"),
            _ => assert!(
                ((left + right) / 2.0 - 400.0).abs() < 0.5,
                "{name}: {alert:?}"
            ),
        }
    }
}

/// The box of the toast `label` (the alert's child) and its title's
/// bounds.
fn box_and_title(app: &Headless, label: &str, title: &str) -> (Bounds, Bounds) {
    let screen = app.screen();
    let alert = screen.id(&format!("role:alert[{label}]")).unwrap();
    let nodes = screen.layout_nodes();
    let boxed = nodes.iter().find(|n| n.parent == alert).unwrap().id;
    (
        bounds(app, &format!("view:{boxed}")),
        bounds(app, &format!("text:{title}")),
    )
}

type Bounds = nsh_core::geometry::Bounds<Points>;

const SAVED: &str = "Event created. Sunday at 9:00";

/// The padding, the title's weight, the width and the alignment of a toast
/// left to the defaults of their new tokens: `toast-padding` (16) inside
/// the border both ways, `font-weight-medium`, the stack's 356, centered.
#[test]
fn the_toasts_look_tokens_keep_its_default_look() {
    let mut app = start::<Basic>(true);
    show(&mut app);
    let (boxed, title) = box_and_title(&app, SAVED, "Event created");
    assert_eq!(boxed.size.width.0, 356.0);
    assert_eq!(title.origin.x.0 - boxed.origin.x.0, 1.0 + 16.0);
    assert_eq!(title.origin.y.0 - boxed.origin.y.0, 1.0 + 16.0);
    let weight = app
        .screen()
        .span_style("text:Event created")
        .unwrap()
        .font_weight;
    assert_eq!(weight, 500);
    // The button, shorter than the two lines of text, centered on them.
    let undo = bounds(&app, "role:button[Undo]");
    let middle = |b: Bounds| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(undo) - middle(boxed)).abs() < 0.5,
        "{undo:?} {boxed:?}"
    );
}

/// A host's toasts: their own padding each way and title weight, as wide
/// as their content between 120 and 300, their parts at the top, at the
/// top center.
#[component]
fn Fitted() -> impl IntoElement {
    app(
        saved,
        hosted(
            ScopeTokens::new()
                .set("toast-placement", ToastPlacement::TopCenter as u8)
                .set("toast-padding-x", 20)
                .set("toast-padding-y", 10)
                .set("toast-title-font-weight", 600)
                .set("toast-fit", 1)
                .set("toast-min-width", 120)
                .set("toast-max-width", 300)
                .set("toast-align", 1),
            toaster(),
        ),
    )
}

#[test]
fn a_hosts_tokens_set_a_toasts_padding_weight_width_and_alignment() {
    let mut app = start::<Fitted>(true);
    show(&mut app);
    let (boxed, title) = box_and_title(&app, SAVED, "Event created");
    assert_eq!(title.origin.x.0 - boxed.origin.x.0, 1.0 + 20.0);
    assert_eq!(title.origin.y.0 - boxed.origin.y.0, 1.0 + 10.0);
    let weight = app
        .screen()
        .span_style("text:Event created")
        .unwrap()
        .font_weight;
    assert_eq!(weight, 600);
    let width = boxed.size.width.0;
    assert!((120.0..300.0).contains(&width), "{boxed:?}");
    let center = boxed.origin.x.0 + width / 2.0;
    assert!((center - 400.0).abs() < 0.5, "{boxed:?}");
    // At the top: the button starts where the text does.
    let undo = bounds(&app, "role:button[Undo]");
    assert_eq!(undo.origin.y.0, title.origin.y.0);
}

/// A host's toasts that drop in.
#[component]
fn Dropping() -> impl IntoElement {
    app(
        saved,
        hosted(ScopeTokens::new().set("toast-motion", 1), toaster()),
    )
}

/// The resting style of the toast `label`'s motion: its spring, if it has
/// one.
fn springs(app: &Headless, styles: &Arc<Mutex<Vec<(NodeId, nsh_core::ViewStyle)>>>) -> bool {
    let alert = app.screen().id(&format!("role:alert[{SAVED}]")).unwrap();
    styles
        .lock()
        .unwrap()
        .iter()
        .rev()
        .find(|(id, _)| *id == alert)
        .and_then(|(_, s)| s.transition.as_ref().map(|t| t.spring.is_some()))
        .unwrap_or(false)
}

/// `toast-motion` 1: the toast starts above its place at 80 %, faded, and
/// comes in on a spring; 0 (the default) slides in without one.
#[test]
fn toast_motion_drops_a_toast_in_on_a_spring() {
    let mut app = start::<Dropping>(true);
    let styles = watch(&mut app);
    show(&mut app);
    let alert = app.screen().id(&format!("role:alert[{SAVED}]")).unwrap();
    let first = styles
        .lock()
        .unwrap()
        .iter()
        .find(|(id, _)| *id == alert)
        .map(|(_, s)| s.clone())
        .unwrap();
    assert!(first.opacity < 1.0, "{first:?}");
    let ops = first.transform.ops();
    let of = |kind| ops.iter().find(|o| o.kind == kind).map(|o| o.value);
    assert_eq!(of(nsh_core::TransformKind::Scale), Some(0.8), "{ops:?}");
    assert!(
        of(nsh_core::TransformKind::TranslateY).is_some_and(|y| y < 0.0),
        "{ops:?}"
    );
    assert!(springs(&app, &styles));

    let mut app = start::<Basic>(true);
    let styles = watch(&mut app);
    show(&mut app);
    assert!(!springs(&app, &styles));
}

/// A host that sets `toast-fit` alone.
#[component]
fn FitOnly() -> impl IntoElement {
    app(
        saved,
        hosted(ScopeTokens::new().set("toast-fit", 1), toaster()),
    )
}

/// On a phone narrower than `toast-min-width` (356) plus the offsets, a
/// fitted toast is no wider than the window less the offsets, centered.
#[test]
fn a_fitted_toast_on_a_narrow_phone_stays_inside_the_window() {
    let mut app = start::<FitOnly>(false);
    app.set_viewport(Viewport::new(px(375.0), px(700.0)))
        .unwrap();
    show(&mut app);
    let (boxed, _) = box_and_title(&app, SAVED, "Event created");
    assert_eq!(boxed.origin.x.0, 16.0, "{boxed:?}");
    assert_eq!(boxed.size.width.0, 375.0 - 32.0, "{boxed:?}");
}

/// Fitted toasts at the bottom left, two of them: the pointer on the front
/// box still spreads the stack out.
#[component]
fn FittedLayered() -> impl IntoElement {
    app(
        make_layered,
        hosted(
            ScopeTokens::new()
                .set("toast-placement", ToastPlacement::BottomLeft as u8)
                .set("toast-fit", 1)
                .set("toast-min-width", 120)
                .set("toast-max-width", 300),
            toaster(),
        ),
    )
}

#[test]
fn a_fitted_toast_sits_at_the_placements_side_and_takes_the_pointer() {
    let mut app = start::<FittedLayered>(true);
    show(&mut app);
    show(&mut app);
    let front = bounds(&app, "role:alert[Newer]");
    let (boxed, _) = box_and_title(&app, "Newer", "Newer");
    assert_eq!(boxed.origin.x.0, front.origin.x.0, "at the left: {boxed:?}");
    assert!(boxed.size.width.0 < 300.0, "{boxed:?}");
    let opacity = |app: &Headless| app.screen().view_style("id:undo").unwrap().unwrap().opacity;
    assert_eq!(opacity(&app), 0.0, "behind the newest");
    app.hover("text:Newer").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert_eq!(opacity(&app), 1.0, "spread out");
}

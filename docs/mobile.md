# Mobile view (air/OS Mobile)

When air/OS Mobile (`MobileShell`) is running, or a 2-in-1 is folded into a tablet with the
shell enabled, EffectCraft's main window fills the screen and switches to a touch layout built
after Mobile Kit's metal look (the early iPhone and iPad). It is laid out like Motion or an
effects compositor on an iPad: the viewer on top, the transport under it, the Timeline below,
and the dense panels (Effects & Presets, Effect Controls, Properties, Project) as sheets on a
phone or a side column on a tablet. The desktop layout, its dock and its workspace are left as
they were: leaving the mobile view brings them back unchanged.

The other Craft apps on air/OS use the same scheme (host event, action sheet, toasts, metal
bars, bottom segments, sheets and side column), so they behave alike.

## Phone and tablet

The window's width decides, as in the other air/OS mobile views: narrower than 18 touch
targets (810 px at the default 12 pt font, so a 720 px phone) is a phone, wider is a tablet.

| | Phone | Tablet |
| --- | --- | --- |
| Top bar | **Projects** (back), the composition's name, Undo, Redo, ⋯ | the same, with buttons for the four panels |
| Middle | viewer, transport, Timeline | viewer, transport, Timeline; the chosen panel in a column on the right |
| Bottom | segments: **Effects**, **Controls**, **Properties**, **Project**; each opens its panel in a bottom sheet (with **Done** and a segmented switch) | none |

- **Transport.** Go to start, step back a frame, Play/Pause, step forward a frame, the timecode
  on an LCD plate, and a scrubber: tap or drag it, or scroll it with a finger. Play/Pause is the
  app's preview (Space on the desktop) with its preferences.
- **Timeline.** The desktop Timeline with its rows at a finger's height (four fifths of the
  touch target instead of 19 px). A finger dragging over it scrolls it (touch scrolling arrives
  as pixel deltas, which follow the finger exactly).
- **⋯** opens Mobile Kit's native action sheet: New Composition, Import File, Save, Save As,
  Add to Render Queue, Render Queue, Composition Settings, Save Frame As, Zoom In, Zoom Out,
  Project Settings, Settings, and Close Project (red). Save confirms with a toast.
- **Projects** is the start screen (the desktop's Home): the project's compositions (tap one to
  open it; the open one has a check mark), New Composition, Import File, then New Project, Open
  Project and the recent projects with their thumbnails. File panels are the native ones.

## How it is built

- `apps/effectcraft-haiku/native/host.cpp`: the `MOBV` resource (`resources/EffectCraft.rdef`)
  lists the app in the shell; `BMobileKit::PrepareWindow` on the main window; on
  `B_MOBILE_VIEW_CHANGED` (which can repeat) the window hides its native menu bar, lifts its size
  limits (the desktop's come back when it leaves) and pushes `PC_MOBILE_VIEW` (`x` 1 or 0).
  `pc_host_touch_target`, `pc_host_mobile_skin` (`CurrentSkin()`), `pc_host_action_sheet` (its
  answer comes back as `PC_SHEET_ANSWER` with the item or -1) and `pc_host_toast`. Mobile Kit's
  header is vendored in `native/mobile-kit/` (see its `UPSTREAM.md`).
- `apps/effectcraft-haiku/src/shell.rs` hands the event, the touch target and the skin to the
  interface, and shows its action sheets and toasts.
- `crates/ui-egui/src/mobile.rs` is the touch layout; `crates/ui-egui/src/mobile/metal.rs` draws
  the metal bars, buttons, segmented controls, sheets and grouped tables (shared with the other
  Crafts). Upstream's files change only where they are hooked in (`lib.rs`, `app.rs`,
  `app/frame.rs`, and `panels/home.rs` making its thumbnail helper `pub(crate)`), so merges from
  upstream stay easy.

## Limits

- MobileShell has no multi-touch, so there is no pinch: the viewer zooms with ⋯ › Zoom In / Zoom
  Out and the viewer's zoom menu.
- The panels in the sheets are the desktop's, with touch spacing: their trees and lists (Effects
  & Presets, Project) keep the desktop's row heights.
- Keyframes are edited in the Timeline as on the desktop; there is no separate touch keyframe
  editor.

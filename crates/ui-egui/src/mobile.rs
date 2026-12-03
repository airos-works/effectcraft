//! The touch layout (air/OS Mobile, a phone or a tablet): what the window shows instead of the
//! menu bar, the Tools bar and the docked panels while the host says the app is in its mobile
//! view ([`Mobile::set_view`]). The project, the selection, playback and the panels' own code are
//! the desktop's; only the frame around them changes, and the desktop workspace comes back as it
//! was when the host leaves the mobile view.
//!
//! - A metal top bar (Mobile Kit's look, [`metal`]): Projects, the composition's name, Undo, Redo
//!   and ⋯, which asks the host for an action sheet with the File and Composition commands.
//! - The Composition viewer on top, a transport bar (start, play/pause, step, the current time and
//!   a scrubber), and the Timeline below it, its rows touch-sized and scrolled by a finger.
//! - Tablet (a window at least 18 touch targets wide): Effects & Presets, Effect Controls,
//!   Properties and Project in a column on the right, toggled from the top bar.
//! - Phone: the same pages in a bottom bar; each opens as a sheet in the timeline's place, the
//!   viewer and the transport staying in view above it.
//! - The project browser: the project's compositions, new projects, compositions and imports, and
//!   the recent projects with their thumbnails.

pub mod metal;

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};
use serde_json::json;

use crate::EffectcraftApp;
use crate::dock::PanelKind;
use crate::i18n::tr;
use metal::{Face, Metrics, Segment, Shape2, Skin, glyph};

/// A page of the side column (tablet) or the bottom sheet (phone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Effects,
    Controls,
    Properties,
    Project,
    /// The Render Queue (from ⋯).
    Render,
}

impl Page {
    /// The pages the segmented control switches between (Render comes from ⋯).
    const SHOWN: [Page; 4] = [Page::Effects, Page::Controls, Page::Properties, Page::Project];

    fn label(self) -> &'static str {
        match self {
            Page::Effects => "Effects",
            Page::Controls => "Controls",
            Page::Properties => "Properties",
            Page::Project => "Project",
            Page::Render => "Render Queue",
        }
    }

    fn panel(self) -> PanelKind {
        match self {
            Page::Effects => PanelKind::EffectsPresets,
            Page::Controls => PanelKind::EffectControls,
            Page::Properties => PanelKind::Properties,
            Page::Project => PanelKind::Project,
            Page::Render => PanelKind::RenderQueue,
        }
    }
}

/// An action sheet the host shows natively (Mobile Kit's `ActionSheet`), answered with
/// [`EffectcraftApp::mobile_answer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetRequest {
    pub id: u32,
    pub title: String,
    pub items: Vec<String>,
    /// The item drawn as destructive (red), if any.
    pub destructive: Option<usize>,
}

/// What an item of the ⋯ sheet runs.
#[derive(Clone, Debug, PartialEq)]
enum Action {
    Command(&'static str, serde_json::Value),
    Page(Page),
}

/// The touch layout's state. The host turns it on and off and answers its action sheets.
#[derive(Default)]
pub struct Mobile {
    on: bool,
    /// The touch target (`TargetSize()`) in physical pixels.
    target_px: f32,
    skin: Option<Skin>,
    /// The project browser is showing.
    browsing: bool,
    /// The phone's sheet, or the tablet's side column.
    sheet: Option<Page>,
    column: Option<Page>,
    requests: Vec<SheetRequest>,
    toasts: Vec<String>,
    next_id: u32,
    pending: Option<(u32, Vec<Action>)>,
    /// Answers waiting for the next pass (they need its context).
    answered: Vec<Action>,
}

impl Mobile {
    /// The host's view changed: `on` for the touch layout (air/OS Mobile), with the touch target
    /// in physical pixels and the kit's colours (`None`: chosen from the interface's lightness).
    pub fn set_view(&mut self, on: bool, target_px: f32, skin: Option<Skin>) {
        if on && !self.on {
            self.browsing = false;
            self.sheet = None;
        }
        self.on = on;
        if target_px.is_finite() && target_px > 0.0 {
            self.target_px = target_px;
        }
        if skin.is_some() {
            self.skin = skin;
        }
    }

    /// Whether the touch layout is on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The action sheets to show, in order.
    pub fn take_requests(&mut self) -> Vec<SheetRequest> {
        std::mem::take(&mut self.requests)
    }

    /// Short confirmations to show (Mobile Kit's `ShowToast`).
    pub fn take_toasts(&mut self) -> Vec<String> {
        std::mem::take(&mut self.toasts)
    }

    fn ask(&mut self, title: String, items: Vec<(String, Action)>, destructive: Option<usize>) {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        let (labels, actions): (Vec<String>, Vec<Action>) = items.into_iter().unzip();
        self.requests.push(SheetRequest { id, title, items: labels, destructive });
        self.pending = Some((id, actions));
    }
}

impl EffectcraftApp {
    /// The host's answer to action sheet `id`: the item's index, or -1 for Cancel. It runs in
    /// the next pass.
    pub fn mobile_answer(&mut self, id: u32, index: i32) {
        let Some((pending, actions)) = self.mobile.pending.take() else { return };
        if pending != id {
            self.mobile.pending = Some((pending, actions));
            return;
        }
        if let Some(action) = usize::try_from(index).ok().and_then(|i| actions.get(i)).cloned() {
            self.mobile.answered.push(action);
        }
    }
}

/// The colours and metrics of this pass.
struct Look {
    skin: Skin,
    m: Metrics,
    phone: bool,
}

fn look(app: &EffectcraftApp, ctx: &egui::Context, width: f32) -> Look {
    let ppp = ctx.pixels_per_point().max(0.1);
    let target = if app.mobile.target_px > 0.0 { app.mobile.target_px / ppp } else { 44.0 };
    let m = Metrics::new(target);
    let skin = app.mobile.skin.unwrap_or_else(|| Skin::for_dark(!app.tokens.kind.is_light()));
    Look { skin, m, phone: width < m.phone_below() }
}

/// Touch spacing for the desktop panels shown in a sheet or the column.
fn touch_spacing(ui: &mut Ui, m: &Metrics) {
    let s = ui.spacing_mut();
    s.interact_size = vec2(m.target, (m.target * 0.72).round());
    s.item_spacing = vec2(8.0, 8.0);
    s.button_padding = vec2(10.0, 7.0);
    s.icon_width = (m.target * 0.42).round();
    s.icon_spacing = 8.0;
    s.slider_width = (m.target * 4.0).round();
    s.scroll.bar_width = 6.0;
}

fn run(app: &mut EffectcraftApp, ctx: &egui::Context, id: &str, params: serde_json::Value) {
    if let Err(e) = crate::menus::invoke(app, ctx, id, params) {
        app.ui.status = e;
    }
}

/// The window's pass in the touch layout: the bars, the viewer, transport and timeline or the
/// project browser, and the sheets. Dialogs and the like are drawn after it, as on the desktop.
pub(crate) fn frame(app: &mut EffectcraftApp, ui: &mut Ui, full: Rect) {
    let ctx = ui.ctx().clone();
    let lk = look(app, &ctx, full.width());
    for action in std::mem::take(&mut app.mobile.answered) {
        match action {
            Action::Command(id, params) => {
                run(app, &ctx, id, params);
                if id == "file.save" && !app.session.is_dirty() {
                    app.mobile.toasts.push(tr("Saved").to_string());
                }
            }
            Action::Page(page) => {
                if lk.phone {
                    app.mobile.sheet = Some(page);
                } else {
                    app.mobile.column = Some(page);
                }
            }
        }
    }
    crate::color_picker::note_dialog(&ctx, app.dialog);
    app.ui.timeline.scope_links(app.session.script_ui.project_epoch);
    // Home (the start screen) is the project browser here.
    if app.ui.start_screen {
        app.ui.start_screen = false;
        app.mobile.browsing = true;
    }
    let browsing = app.mobile.browsing || app.session.active_comp().is_none();
    if !lk.phone {
        app.mobile.sheet = None;
    }
    let bar_h = lk.m.bar();
    let top = Rect::from_min_size(full.min, vec2(full.width(), bar_h));
    if browsing {
        top_bar_browser(app, ui, top, &lk);
        browser(app, ui, Rect::from_min_max(pos2(full.left(), top.bottom()), full.max), &lk);
        return;
    }
    top_bar_viewer(app, ui, top, &lk);
    let mut body = Rect::from_min_max(pos2(full.left(), top.bottom()), full.max);
    if lk.phone {
        let bottom = Rect::from_min_max(pos2(full.left(), full.bottom() - bar_h), full.max);
        body.max.y = bottom.top();
        bottom_bar(app, ui, bottom, &lk);
    } else if let Some(page) = app.mobile.column {
        let w = (lk.m.target * 8.0).min(body.width() * 0.45).round();
        let col = Rect::from_min_max(pos2(body.right() - w, body.top()), body.max);
        body.max.x = col.left();
        side_column(app, ui, col, page, &lk);
    }
    // The viewer over the transport and the timeline (or the phone's sheet).
    let lower = if lk.phone { 0.5 } else { 0.42 };
    let lower_h = (body.height() * lower).max(lk.m.target * 3.0).min(body.height() - lk.m.target * 3.0).max(0.0);
    let transport_h = bar_h;
    let viewer = Rect::from_min_max(body.min, pos2(body.right(), body.bottom() - lower_h - transport_h));
    let transport = Rect::from_min_max(pos2(body.left(), viewer.bottom()), pos2(body.right(), viewer.bottom() + transport_h));
    let lower = Rect::from_min_max(pos2(body.left(), transport.bottom()), body.max);
    panel(app, ui, crate::panels::viewers::active_panel(app), viewer, "mobile-viewer", &lk, false);
    transport_bar(app, ui, transport, &lk);
    match app.mobile.sheet.filter(|_| lk.phone) {
        // The sheet covers the bottom bar too, as it has its own switch and Done.
        Some(page) => bottom_sheet(app, ui, Rect::from_min_max(lower.min, full.max), page, &lk),
        None => panel(app, ui, PanelKind::Timeline, lower, "mobile-timeline", &lk, true),
    }
}

// #pragma mark - Bars

fn glyph_button(ui: &mut Ui, rect: Rect, id: &str, paint: &dyn Fn(&Ui, Rect, Color32), lk: &Look, on: bool, enabled: bool) -> bool {
    metal::button(ui, rect, egui::Id::unique(("mobile-glyph", id)), &Face::glyph(paint), Shape2::Plain, &lk.skin, &lk.m, on, enabled).clicked()
}

fn title(ui: &Ui, rect: Rect, text: &str, lk: &Look) {
    let painter = ui.painter_at(rect);
    metal::engraved_fit(&painter, rect.center(), Align2::CENTER_CENTER, text, lk.m.title_font(), lk.skin.control_text, lk.skin.control_emboss, rect.width());
}

/// The project's name: its file's, or Untitled; with • while it has unsaved changes.
fn project_name(app: &EffectcraftApp) -> String {
    let name = app
        .session
        .path
        .as_deref()
        .and_then(|p| std::path::Path::new(p).file_stem().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_else(|| tr("Untitled Project").to_string());
    if app.session.is_dirty() { format!("{name} •") } else { name }
}

/// The browser's bar: its title, New Composition, Open and ⋯.
fn top_bar_browser(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, lk: &Look) {
    metal::bar(ui.painter(), rect, &lk.skin, false);
    let ctx = ui.ctx().clone();
    let t = lk.m.target;
    let inset = lk.m.inset();
    let mut right = rect.right() - inset;
    let slot = |right: &mut f32, w: f32| {
        *right -= w;
        Rect::from_min_size(pos2(*right, rect.top() + 1.0), vec2(w, t))
    };
    let more = slot(&mut right, t);
    if glyph_button(ui, more, "browser-more", &|ui: &Ui, r, c| glyph::more(ui.painter(), r, c), lk, false, true) {
        app.mobile.ask(
            tr("EffectCraft").to_string(),
            vec![
                (tr("New Project").to_string(), Action::Command("file.newProject", json!({}))),
                (tr("Open Project…").to_string(), Action::Command("file.open", json!({}))),
                (tr("Import File…").to_string(), Action::Command("file.import", json!({}))),
                (tr("Settings…").to_string(), Action::Command("app.settings", json!({"page": "general"}))),
            ],
            None,
        );
    }
    let open = slot(&mut right, t);
    if glyph_button(ui, open, "browser-open", &|ui: &Ui, r, c| glyph::folder(ui.painter(), r, c), lk, false, true) {
        run(app, &ctx, "file.open", json!({}));
    }
    let new = slot(&mut right, t);
    if glyph_button(ui, new, "browser-new", &|ui: &Ui, r, c| glyph::add(ui.painter(), r, c), lk, false, true) {
        run(app, &ctx, "comp.new", json!({}));
    }
    let mut left = rect.left() + inset;
    if let Some(name) = app.session.active_comp_id().and_then(|c| app.session.project.item(c)).map(|i| i.name.clone()) {
        // Back to the composition that was showing.
        let w = metal::button_width(ui, &Face::label(&name), Shape2::Back, &lk.m).min(rect.width() * 0.3);
        let r = Rect::from_min_size(pos2(left, rect.top() + 1.0), vec2(w, t));
        if metal::button(ui, r, egui::Id::unique("mobile-browser-back"), &Face::label(&name), Shape2::Back, &lk.skin, &lk.m, false, true).clicked() {
            app.mobile.browsing = false;
        }
        left = r.right();
    }
    let room = (rect.center().x - left).min(right - rect.center().x) * 2.0 - inset * 2.0;
    title(ui, Rect::from_center_size(rect.center(), vec2(room.max(0.0), t)), tr("Projects"), lk);
}

/// The viewer's bar: Projects, the composition's name, Undo, Redo, the tablet's page toggles and ⋯.
fn top_bar_viewer(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, lk: &Look) {
    metal::bar(ui.painter(), rect, &lk.skin, false);
    let ctx = ui.ctx().clone();
    let t = lk.m.target;
    let inset = lk.m.inset();
    let back_label = tr("Projects").to_string();
    let bw = metal::button_width(ui, &Face::label(&back_label), Shape2::Back, &lk.m);
    let back = Rect::from_min_size(pos2(rect.left() + inset, rect.top() + 1.0), vec2(bw, t));
    if metal::button(ui, back, egui::Id::unique("mobile-back"), &Face::label(&back_label), Shape2::Back, &lk.skin, &lk.m, false, true).clicked() {
        app.mobile.browsing = true;
        app.mobile.sheet = None;
    }
    let mut right = rect.right() - inset;
    let mut slot = |w: f32| {
        right -= w;
        Rect::from_min_size(pos2(right, rect.top() + 1.0), vec2(w, t))
    };
    let more = slot(t);
    if glyph_button(ui, more, "more", &|ui: &Ui, r, c| glyph::more(ui.painter(), r, c), lk, false, true) {
        more_sheet(app);
    }
    if !lk.phone {
        for page in Page::SHOWN.iter().rev() {
            let r = slot(t);
            let on = app.mobile.column == Some(*page);
            if glyph_button(ui, r, page.label(), &page_glyph(*page), lk, on, true) {
                app.mobile.column = if on { None } else { Some(*page) };
            }
        }
        slot(inset * 2.0);
    }
    let redo_enabled = !app.session.history.redo.is_empty();
    let undo_enabled = !app.session.history.undo.is_empty();
    let redo = slot(t);
    if glyph_button(ui, redo, "redo", &|ui: &Ui, r, c| glyph::undo(ui.painter(), r, c, true), lk, false, redo_enabled) {
        run(app, &ctx, "edit.redo", json!({}));
    }
    let undo = slot(t);
    if glyph_button(ui, undo, "undo", &|ui: &Ui, r, c| glyph::undo(ui.painter(), r, c, false), lk, false, undo_enabled) {
        run(app, &ctx, "edit.undo", json!({}));
    }
    let comp = app.session.active_comp_id().and_then(|c| app.session.project.item(c)).map(|i| i.name.clone()).unwrap_or_default();
    let left = back.right() + inset;
    let room = (rect.center().x - left).min(right - rect.center().x) * 2.0 - inset;
    let tr_rect = if room > t * 2.0 {
        Rect::from_center_size(rect.center(), vec2(room, t))
    } else {
        Rect::from_min_max(pos2(left, rect.top()), pos2(right - inset, rect.bottom()))
    };
    if tr_rect.width() > t {
        title(ui, tr_rect, &comp, lk);
    }
}

fn page_glyph(page: Page) -> impl Fn(&Ui, Rect, Color32) {
    move |ui: &Ui, r: Rect, c: Color32| match page {
        Page::Effects => glyph::effects(ui.painter(), r, c),
        Page::Controls => glyph::sliders(ui.painter(), r, c),
        Page::Properties => glyph::list(ui.painter(), r, c),
        Page::Project => glyph::folder(ui.painter(), r, c),
        Page::Render => glyph::document(ui.painter(), r, c),
    }
}

/// ⋯ on the viewer: the File and Composition commands as the host's action sheet.
fn more_sheet(app: &mut EffectcraftApp) {
    let items: Vec<(String, Action)> = vec![
        (tr("New Composition…").to_string(), Action::Command("comp.new", json!({}))),
        (tr("Import File…").to_string(), Action::Command("file.import", json!({}))),
        (tr("Save").to_string(), Action::Command("file.save", json!({}))),
        (tr("Save As…").to_string(), Action::Command("file.saveAs", json!({}))),
        (tr("Add to Render Queue").to_string(), Action::Command("renderQueue.add", json!({}))),
        (tr("Render Queue").to_string(), Action::Page(Page::Render)),
        (tr("Composition Settings…").to_string(), Action::Command("comp.settings", json!({}))),
        (tr("Save Frame As…").to_string(), Action::Command("comp.saveFrameAs", json!({}))),
        (tr("Zoom In").to_string(), Action::Command("view.zoomIn", json!({}))),
        (tr("Zoom Out").to_string(), Action::Command("view.zoomOut", json!({}))),
        (tr("Project Settings…").to_string(), Action::Command("file.projectSettings", json!({}))),
        (tr("Settings…").to_string(), Action::Command("app.settings", json!({"page": "general"}))),
        (tr("Close Project").to_string(), Action::Command("file.closeProject", json!({}))),
    ];
    let destructive = Some(items.len() - 1);
    app.mobile.ask(project_name(app), items, destructive);
}

/// The phone's bottom bar: the pages, each opening its sheet.
fn bottom_bar(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, lk: &Look) {
    metal::bar(ui.painter(), rect, &lk.skin, true);
    let inset = lk.m.inset();
    let labels: Vec<String> = Page::SHOWN.iter().map(|p| tr(p.label()).to_string()).collect();
    let glyphs: Vec<_> = Page::SHOWN.iter().map(|p| page_glyph(*p)).collect();
    let r = rect.shrink2(vec2(inset * 2.0, 1.0));
    let narrow = r.width() < lk.m.target * 10.0;
    let segments: Vec<Segment<'_>> = labels
        .iter()
        .zip(&glyphs)
        .map(|(l, g)| Segment { face: if narrow { Face::glyph(g) } else { Face { label: Some(l), glyph: Some(g) } }, enabled: true })
        .collect();
    let selected = app.mobile.sheet.and_then(|s| Page::SHOWN.iter().position(|p| *p == s));
    if let Some(i) = metal::segmented(ui, r, egui::Id::unique("mobile-bottom-pages"), &segments, selected, &lk.skin, &lk.m) {
        let page = Page::SHOWN.get(i).copied();
        app.mobile.sheet = if app.mobile.sheet == page { None } else { page };
    }
}

/// The transport: back to the start, step back, play or pause, step on, the current time in an
/// LCD and a scrubber over the composition's duration.
fn transport_bar(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, lk: &Look) {
    metal::bar(ui.painter(), rect, &lk.skin, false);
    let Some(comp) = app.session.active_comp_arc() else { return };
    let t = lk.m.target;
    let inset = lk.m.inset();
    let rate = comp.frame_rate;
    let step = rate.frame_duration();
    let now = app.session.time();
    let playing = app.playback.playing;
    let mut x = rect.left() + inset;
    let mut cell = |w: f32| {
        let r = Rect::from_min_size(pos2(x, rect.top() + 1.0), vec2(w, t));
        x += w;
        r
    };
    let start = |ui: &Ui, r: Rect, c: Color32| glyph::skip(ui.painter(), r, c, false);
    let back = |ui: &Ui, r: Rect, c: Color32| glyph::chevron(ui.painter(), r, c, false);
    let play = |ui: &Ui, r: Rect, c: Color32| {
        if playing {
            glyph::pause(ui.painter(), r, c);
        } else {
            glyph::play(ui.painter(), r, c);
        }
    };
    let on = |ui: &Ui, r: Rect, c: Color32| glyph::chevron(ui.painter(), r, c, true);
    let segs = [
        Segment { face: Face::glyph(&start), enabled: true },
        Segment { face: Face::glyph(&back), enabled: true },
        Segment { face: Face::glyph(&play), enabled: true },
        Segment { face: Face::glyph(&on), enabled: true },
    ];
    let controls = cell((t * 1.15 * 4.0).round());
    let mut set = None;
    match metal::segmented(ui, controls, egui::Id::unique("mobile-transport"), &segs, None, &lk.skin, &lk.m) {
        Some(0) => set = Some(effectcraft_engine::time::Tick::ZERO),
        Some(1) => set = Some(now - step),
        Some(2) => {
            let at = app.now;
            app.toggle_play(at);
        }
        Some(3) => set = Some(now + step),
        _ => {}
    }
    if let Some(t) = set {
        if app.playback.playing {
            app.stop();
        }
        app.session.set_time(t.max(effectcraft_engine::time::Tick::ZERO).min(comp.duration));
    }
    x += inset * 2.0;
    // The LCD with the current time.
    let display = Rect::from_min_size(pos2(x, rect.top() + 1.0), vec2((t * 3.2).round(), t));
    let lcd = metal::plate_rect(display, &lk.m);
    let painter = ui.painter_at(rect);
    let (top, bottom) = if lk.skin.dark { (Color32::from_rgb(60, 64, 68), Color32::from_rgb(34, 36, 40)) } else { (Color32::from_rgb(251, 252, 249), Color32::from_rgb(220, 223, 217)) };
    metal::fill_gradient(&painter, lcd, (lcd.height() / 6.0).ceil(), lk.skin.control_border, lk.skin.control_border);
    metal::fill_gradient(&painter, lcd.shrink(1.0), (lcd.height() / 6.0).ceil() - 1.0, top, bottom);
    let text = effectcraft_engine::time::format_timecode_frames(rate.frame_at(now), rate, false);
    let ink = if lk.skin.dark { Color32::from_gray(238) } else { Color32::from_gray(24) };
    painter.text(lcd.center(), Align2::CENTER_CENTER, text, egui::FontId::monospace(lk.m.font() * 1.1), ink);
    x = display.right() + inset * 2.0;
    // The scrubber: the duration, the work area and the playhead; a tap or a held drag moves the
    // time.
    let track_area = Rect::from_min_max(pos2(x, rect.top() + 1.0), pos2(rect.right() - inset * 2.0, rect.top() + 1.0 + t));
    if track_area.width() < t {
        return;
    }
    let track = Rect::from_center_size(track_area.center(), vec2(track_area.width(), (lk.m.font() * 0.7).max(5.0)));
    metal::fill_gradient(&painter, track, track.height() / 2.0, lk.skin.track_top, lk.skin.track_bottom);
    let dur = comp.duration.0.max(1) as f32;
    let frac = (now.0 as f32 / dur).clamp(0.0, 1.0);
    let filled = Rect::from_min_max(track.min, pos2(track.left() + track.width() * frac, track.bottom()));
    metal::fill_gradient(&painter, filled, track.height() / 2.0, lk.skin.track_fill, lk.skin.track_fill);
    let head = pos2(track.left() + track.width() * frac, track.center().y);
    let knob = lk.m.plate() * 0.36;
    painter.circle_filled(head + vec2(0.0, 1.0), knob, lk.skin.control_emboss);
    painter.circle_filled(head, knob, lk.skin.knob_border);
    metal::fill_gradient(&painter, Rect::from_center_size(head, egui::Vec2::splat(knob * 2.0 - 2.0)), knob - 1.0, lk.skin.knob_top, lk.skin.knob_bottom);
    painter.circle_filled(head, knob * 0.3, lk.skin.playhead);
    let resp = ui.interact(track_area, egui::Id::unique("mobile-scrub"), Sense::click_and_drag());
    // A finger dragged along it arrives as touch scrolling: it moves the time by its pixels.
    let scroll = if resp.hovered() { ui.input(|i| i.smooth_scroll_delta) } else { egui::Vec2::ZERO };
    let to = if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.clicked() || resp.dragged()) {
        Some(((p.x - track.left()) / track.width()).clamp(0.0, 1.0))
    } else if scroll.x.abs() > 0.0 || scroll.y.abs() > 0.0 {
        let d = if scroll.x.abs() > scroll.y.abs() { -scroll.x } else { -scroll.y };
        Some((frac + d / track.width()).clamp(0.0, 1.0))
    } else {
        None
    };
    if let Some(f) = to {
        if app.playback.playing {
            app.stop();
        }
        let tick = effectcraft_engine::time::Tick((f64::from(f) * comp.duration.0 as f64).round() as i64);
        app.session.set_time(rate.tick_of(rate.frame_at(tick)).min(comp.duration));
    }
}

// #pragma mark - Panels, sheets and the column

/// A desktop panel `kind` in `rect`, with touch spacing (`touch`) where it has controls.
fn panel(app: &mut EffectcraftApp, ui: &mut Ui, kind: PanelKind, rect: Rect, salt: &str, lk: &Look, touch: bool) {
    let mut child = ui.new_child(
        egui::UiBuilder::new().max_rect(rect).id_salt(salt).ui_stack_info(egui::UiStackInfo::default().with_tag(crate::widgets::PANEL_TAG)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.painter().rect_filled(rect, 0.0, app.tokens.panel_bg);
    if touch {
        touch_spacing(&mut child, &lk.m);
    }
    if child.input(|i| i.pointer.any_pressed()) && child.rect_contains_pointer(rect) {
        let ctx = child.ctx().clone();
        app.focus_panel(&ctx, kind);
    }
    // The Timeline's layer and property rows at a finger's height (its row height is the
    // theme's; the desktop's comes back after).
    let desktop_row = app.tokens.row_h;
    if kind == PanelKind::Timeline {
        app.tokens.row_h = (lk.m.target * 0.8).round().max(desktop_row);
    }
    crate::panels::show(app, &mut child, kind, rect);
    app.tokens.row_h = desktop_row;
}

/// The segmented control over a sheet or the column: its pages.
fn page_switch(ui: &mut Ui, rect: Rect, page: Page, lk: &Look) -> Option<Page> {
    let labels: Vec<String> = Page::SHOWN.iter().map(|p| tr(p.label()).to_string()).collect();
    let glyphs: Vec<_> = Page::SHOWN.iter().map(|p| page_glyph(*p)).collect();
    let narrow = rect.width() < lk.m.target * 9.0;
    let segments: Vec<Segment<'_>> =
        labels.iter().zip(&glyphs).map(|(l, g)| Segment { face: if narrow { Face::glyph(g) } else { Face::label(l) }, enabled: true }).collect();
    let selected = Page::SHOWN.iter().position(|p| *p == page);
    metal::segmented(ui, rect, egui::Id::unique("mobile-pages"), &segments, selected, &lk.skin, &lk.m).and_then(|i| Page::SHOWN.get(i).copied())
}

/// The phone's sheet in `rect`: a page, with Done.
fn bottom_sheet(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, page: Page, lk: &Look) {
    let radius = (lk.m.target * 0.28).round();
    let _ = ui.interact(rect, egui::Id::unique("mobile-sheet-back"), Sense::click_and_drag());
    metal::sheet(ui.painter(), rect, &lk.skin, radius, true);
    let t = lk.m.target;
    let inset = lk.m.inset() * 2.0;
    let head = Rect::from_min_size(pos2(rect.left() + inset, rect.top() + radius), vec2(rect.width() - inset * 2.0, t));
    let done_label = tr("Done").to_string();
    let dw = metal::button_width(ui, &Face::label(&done_label), Shape2::Rounded, &lk.m);
    let done = Rect::from_min_size(pos2(head.right() - dw, head.top()), vec2(dw, t));
    if metal::button(ui, done, egui::Id::unique("mobile-sheet-done"), &Face::label(&done_label), Shape2::Rounded, &lk.skin, &lk.m, false, true).clicked() {
        app.mobile.sheet = None;
        return;
    }
    let title_rect = Rect::from_min_max(head.min, pos2(done.left() - inset, head.bottom()));
    // The sheet covers the bottom bar, so it switches between the pages itself; the Render
    // Queue (from ⋯) has its name instead.
    if Page::SHOWN.contains(&page) {
        if let Some(p) = page_switch(ui, title_rect, page, lk) {
            app.mobile.sheet = Some(p);
        }
    } else {
        ui.painter_at(title_rect).text(title_rect.left_center(), Align2::LEFT_CENTER, tr(page.label()), lk.m.title_font(), lk.skin.page_text);
    }
    let body = Rect::from_min_max(pos2(rect.left() + 2.0, head.bottom() + 6.0), pos2(rect.right() - 2.0, rect.bottom() - 6.0));
    panel(app, ui, page.panel(), body, "mobile-sheet-body", lk, true);
}

/// The tablet's column on the right: a page.
fn side_column(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, page: Page, lk: &Look) {
    let _ = ui.interact(rect, egui::Id::unique("mobile-column-back"), Sense::click_and_drag());
    metal::sheet(ui.painter(), rect, &lk.skin, 0.0, false);
    let inset = lk.m.inset() * 2.0;
    let head = Rect::from_min_size(pos2(rect.left() + inset, rect.top() + 6.0), vec2(rect.width() - inset * 2.0, lk.m.target));
    if let Some(p) = page_switch(ui, head, page, lk) {
        app.mobile.column = Some(p);
    }
    let body = Rect::from_min_max(pos2(rect.left() + 2.0, head.bottom() + 6.0), pos2(rect.right(), rect.bottom()));
    panel(app, ui, page.panel(), body, "mobile-column-body", lk, true);
}

// #pragma mark - Project browser

/// The project's compositions, new things, and the recent projects.
fn browser(app: &mut EffectcraftApp, ui: &mut Ui, rect: Rect, lk: &Look) {
    metal::page(ui.painter(), rect, &lk.skin);
    let ctx = ui.ctx().clone();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("mobile-browser").layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let t = lk.m.target;
    let (text, detail) = metal::row_text(&lk.skin);
    let side = (lk.m.inset() * 3.0).max((rect.width() - t * 18.0) / 2.0);
    let mut actions: Vec<(&'static str, serde_json::Value)> = Vec::new();
    egui::ScrollArea::vertical().id_salt("mobile-browser-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        let width = ui.available_width() - side * 2.0;
        let x0 = ui.max_rect().left() + side;
        let heading = |ui: &mut Ui, label: &str| {
            ui.add_space(t * 0.4);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), t * 0.7), Sense::hover());
            ui.painter().text(pos2(x0 + 4.0, r.bottom() - 4.0), Align2::LEFT_BOTTOM, label, egui::FontId::proportional(lk.m.font() * 1.05), lk.skin.page_secondary);
        };
        // The compositions of the open project.
        let active = app.session.active_comp_id();
        let mut comps: Vec<(effectcraft_engine::project::ItemId, String, String)> = app
            .session
            .project
            .comps()
            .map(|(id, c)| {
                let name = app.session.project.item(*id).map(|i| i.name.clone()).unwrap_or_default();
                let fps = c.frame_rate.as_f64();
                (*id, name, format!("{} × {}, {:.2} s, {} fps", c.width, c.height, c.duration.seconds(), (fps * 100.0).round() / 100.0))
            })
            .collect();
        comps.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        heading(ui, &format!("{}: {}", project_name(app).trim_end_matches(" •"), tr("Compositions")));
        let row_h = (t * 1.25).round();
        let mut rows: Vec<(String, String, Option<(&'static str, serde_json::Value)>, bool, u8)> =
            comps.iter().map(|(id, name, info)| (name.clone(), info.clone(), Some(("comp.open", json!({"comp": id.0}))), active == Some(*id), 0)).collect();
        rows.push((tr("New Composition…").to_string(), tr("Size, frame rate and duration").to_string(), Some(("comp.new", json!({}))), false, 1));
        rows.push((tr("Import File…").to_string(), tr("Footage, images, audio and projects").to_string(), Some(("file.import", json!({}))), false, 2));
        if let Some(a) = table(ui, x0, width, row_h, &rows, lk, "comps") {
            actions.push(a);
        }
        // Recent projects, with their thumbnails.
        heading(ui, tr("Recent Projects"));
        let entries = crate::panels::home::recent_entries(&app.session.prefs);
        let mut rows: Vec<(String, String, Option<(&'static str, serde_json::Value)>, bool, u8)> = vec![
            (tr("New Project").to_string(), tr("An empty project").to_string(), Some(("file.newProject", json!({}))), false, 1),
            (tr("Open Project…").to_string(), tr("Browse the disk").to_string(), Some(("file.open", json!({}))), false, 2),
        ];
        rows.extend(entries.iter().take(12).map(|e| {
            let sub = if e.exists { e.folder.clone() } else { format!("{} {}", e.folder, tr("(missing)")) };
            (e.name.clone(), sub, Some(("file.openRecent", json!({"index": e.index}))), false, 3)
        }));
        let thumbs: Vec<Option<egui::TextureHandle>> =
            std::iter::repeat_n(None, 2).chain(entries.iter().take(12).map(|e| crate::panels::home::thumb_texture(app, &ctx, &e.path))).collect();
        if let Some(a) = table_with_thumbs(ui, x0, width, row_h, &rows, &thumbs, lk, "recent", (text, detail)) {
            actions.push(a);
        }
        ui.add_space(t);
    });
    for (id, params) in actions {
        let opens_comp = id == "comp.open";
        let before = (app.session.path.clone(), app.session.revision);
        run(app, &ctx, id, params);
        let changed = (app.session.path.clone(), app.session.revision) != before;
        if opens_comp || (changed && app.session.active_comp().is_some()) || id == "comp.new" {
            app.mobile.browsing = app.session.active_comp().is_none();
        }
    }
}

type Row = (String, String, Option<(&'static str, serde_json::Value)>, bool, u8);

/// A grouped table of rows (title, detail, what a tap runs, checked, glyph: 0 composition, 1 new,
/// 2 open, 3 a file).
fn table(ui: &mut Ui, x0: f32, width: f32, row_h: f32, rows: &[Row], lk: &Look, salt: &str) -> Option<(&'static str, serde_json::Value)> {
    let colours = metal::row_text(&lk.skin);
    table_with_thumbs(ui, x0, width, row_h, rows, &[], lk, salt, colours)
}

#[allow(clippy::too_many_arguments)]
fn table_with_thumbs(
    ui: &mut Ui,
    x0: f32,
    width: f32,
    row_h: f32,
    rows: &[Row],
    thumbs: &[Option<egui::TextureHandle>],
    lk: &Look,
    salt: &str,
    (text, detail): (Color32, Color32),
) -> Option<(&'static str, serde_json::Value)> {
    let t = lk.m.target;
    let (group, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h * rows.len() as f32), Sense::hover());
    let group = Rect::from_min_size(pos2(x0, group.top()), vec2(width, group.height()));
    metal::row_group(ui.painter(), group, &lk.skin, 8.0);
    let mut chosen = None;
    for (k, (name, sub, action, checked, kind)) in rows.iter().enumerate() {
        let r = Rect::from_min_size(pos2(group.left(), group.top() + k as f32 * row_h), vec2(group.width(), row_h));
        let resp = ui.interact(r, egui::Id::unique(("mobile-row", salt, k)), Sense::click());
        let down = resp.is_pointer_button_down_on();
        if down {
            ui.painter().rect_filled(r.shrink(1.0), 7.0, lk.skin.display_active);
        }
        let (tc, dc) = if down { (Color32::WHITE, Color32::WHITE) } else { (text, detail) };
        if k > 0 {
            ui.painter().hline(r.left() + t..=r.right(), r.top(), egui::Stroke::new(1.0, detail.gamma_multiply(0.4)));
        }
        let mut text_x = r.left() + t * 1.15;
        let thumb = thumbs.get(k).cloned().flatten();
        if let Some(tex) = thumb {
            let tr_ = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - row_h * 0.33), vec2(row_h * 0.66 * 16.0 / 9.0, row_h * 0.66));
            ui.painter().image(tex.id(), tr_, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            text_x = tr_.right() + 10.0;
        } else {
            let gr = Rect::from_center_size(pos2(r.left() + t * 0.55, r.center().y), egui::Vec2::splat(t * 0.55));
            match kind {
                0 => crate::icons::paint(ui.painter(), gr, crate::icons::Icon::Comp, tc),
                1 => glyph::add(ui.painter(), gr, tc),
                2 => glyph::folder(ui.painter(), gr, tc),
                _ => glyph::document(ui.painter(), gr, tc),
            }
        }
        let painter = ui.painter_at(Rect::from_min_max(pos2(text_x, r.top()), pos2(r.right() - t * 0.8, r.bottom())));
        painter.text(pos2(text_x, r.center().y - 1.0), Align2::LEFT_BOTTOM, name, lk.m.label_font(), tc);
        painter.text(pos2(text_x, r.center().y + 1.0), Align2::LEFT_TOP, sub, egui::FontId::proportional(lk.m.font() * 0.85), dc);
        let acc = Rect::from_center_size(pos2(r.right() - t * 0.4, r.center().y), egui::Vec2::splat(t * 0.4));
        if *checked {
            glyph::check(ui.painter(), acc, if down { tc } else { lk.skin.display_active });
        } else {
            glyph::chevron(ui.painter(), acc, dc, true);
        }
        if resp.clicked() {
            chosen = action.clone();
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_from_the_host_reads_the_kit_order() {
        let mut raw = [[0u8; 4]; metal::SKIN_COLOURS];
        raw[0] = [1, 2, 3, 255];
        raw[20] = [9, 8, 7, 255];
        let skin = Skin::from_rgba(&raw, true).unwrap();
        assert_eq!(skin.bar_top, Color32::from_rgb(1, 2, 3));
        assert_eq!(skin.display_active, Color32::from_rgb(9, 8, 7));
        assert!(Skin::from_rgba(&raw[..10], false).is_none());
    }

    #[test]
    fn sheet_answers_only_for_their_id() {
        let mut app = EffectcraftApp::new(effectcraft_engine::Session::new());
        app.mobile.ask("t".into(), vec![("Zoom In".into(), Action::Command("view.zoomIn", json!({})))], None);
        let req = app.mobile.take_requests();
        assert_eq!(req.len(), 1);
        app.mobile_answer(req[0].id + 1, 0);
        assert!(app.mobile.answered.is_empty());
        app.mobile_answer(req[0].id, 0);
        assert_eq!(app.mobile.answered.len(), 1);
        app.mobile_answer(req[0].id, 0);
        assert_eq!(app.mobile.answered.len(), 1);
    }
}

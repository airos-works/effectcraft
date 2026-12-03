//! Mobile Kit's materials drawn with egui: the brushed metal bars, the glossy plates of its
//! buttons and segmented controls, glyph buttons cut into a bar, and the paper of a page, with the
//! kit's metrics (everything follows the touch target `TargetSize()`, which is 3.75 times the
//! system font). air/OS Mobile's own applications draw these with the Interface Kit; a Craft app
//! draws its whole window with egui, so it paints the same shapes in the same colours (`Skin`, the
//! host's `CurrentSkin()`) and keeps the family look.
//!
//! Only egui: the same file serves every Craft app's touch layout.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};

/// The kit's material colours (`BMobileKit::Skin`), as the host reads them from `CurrentSkin()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub bar_top: Color32,
    pub bar_bottom: Color32,
    pub bar_highlight: Color32,
    pub bar_edge: Color32,
    pub control_top: Color32,
    pub control_bottom: Color32,
    pub control_border: Color32,
    pub control_text: Color32,
    pub control_emboss: Color32,
    pub pressed_top: Color32,
    pub pressed_bottom: Color32,
    pub selected_top: Color32,
    pub selected_bottom: Color32,
    pub selected_text: Color32,
    pub selected_emboss: Color32,
    pub display_active: Color32,
    pub track_top: Color32,
    pub track_bottom: Color32,
    pub track_fill: Color32,
    pub playhead: Color32,
    pub knob_top: Color32,
    pub knob_bottom: Color32,
    pub knob_border: Color32,
    pub page_top: Color32,
    pub page_bottom: Color32,
    pub page_text: Color32,
    pub page_secondary: Color32,
    /// Graphite (the dark panel colour), not aluminium.
    pub dark: bool,
}

/// The number of colours in the kit's `Skin` struct, in its declaration order.
pub const SKIN_COLOURS: usize = 41;

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const fn ca(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

impl Skin {
    /// The light material set (`AluminiumSkin()` in the kit).
    pub const fn aluminium() -> Self {
        Self {
            bar_top: c(230, 231, 233),
            bar_bottom: c(168, 170, 175),
            bar_highlight: ca(255, 255, 255, 210),
            bar_edge: c(82, 83, 87),
            control_top: c(251, 251, 252),
            control_bottom: c(207, 208, 212),
            control_border: c(112, 113, 118),
            control_text: c(62, 64, 69),
            control_emboss: ca(255, 255, 255, 190),
            pressed_top: c(160, 162, 168),
            pressed_bottom: c(198, 200, 205),
            selected_top: c(126, 128, 134),
            selected_bottom: c(166, 168, 174),
            selected_text: c(255, 255, 255),
            selected_emboss: ca(0, 0, 0, 120),
            display_active: c(36, 112, 226),
            track_top: c(142, 143, 147),
            track_bottom: c(204, 205, 208),
            track_fill: c(88, 90, 95),
            playhead: c(244, 132, 24),
            knob_top: c(255, 255, 255),
            knob_bottom: c(196, 198, 203),
            knob_border: c(104, 105, 110),
            page_top: c(248, 248, 249),
            page_bottom: c(224, 225, 228),
            page_text: c(22, 22, 24),
            page_secondary: c(108, 110, 115),
            dark: false,
        }
    }

    /// The dark material set (`GraphiteSkin()` in the kit).
    pub const fn graphite() -> Self {
        Self {
            bar_top: c(82, 84, 89),
            bar_bottom: c(38, 39, 42),
            bar_highlight: ca(255, 255, 255, 56),
            bar_edge: c(8, 8, 10),
            control_top: c(100, 102, 108),
            control_bottom: c(58, 60, 64),
            control_border: c(16, 16, 18),
            control_text: c(228, 229, 232),
            control_emboss: ca(0, 0, 0, 170),
            pressed_top: c(38, 39, 42),
            pressed_bottom: c(60, 62, 66),
            selected_top: c(26, 27, 30),
            selected_bottom: c(48, 50, 54),
            selected_text: c(255, 255, 255),
            selected_emboss: ca(0, 0, 0, 190),
            display_active: c(96, 164, 255),
            track_top: c(20, 20, 23),
            track_bottom: c(52, 53, 57),
            track_fill: c(150, 153, 160),
            playhead: c(250, 146, 40),
            knob_top: c(170, 172, 178),
            knob_bottom: c(98, 100, 105),
            knob_border: c(12, 12, 14),
            page_top: c(46, 47, 50),
            page_bottom: c(28, 29, 31),
            page_text: c(236, 236, 238),
            page_secondary: c(158, 160, 165),
            dark: true,
        }
    }

    /// The set that goes with a light or dark interface, when the host can't say.
    pub const fn for_dark(dark: bool) -> Self {
        if dark { Self::graphite() } else { Self::aluminium() }
    }

    /// The kit's `Skin` as the host copied it: [`SKIN_COLOURS`] RGBA colours in declaration order
    /// (`barTop`, `barBottom`, … `stage`). `None` for a short copy.
    pub fn from_rgba(raw: &[[u8; 4]], dark: bool) -> Option<Self> {
        if raw.len() < SKIN_COLOURS {
            return None;
        }
        let k = |i: usize| raw.get(i).map_or(Color32::TRANSPARENT, |&[r, g, b, a]| Color32::from_rgba_unmultiplied(r, g, b, a));
        Some(Self {
            bar_top: k(0),
            bar_bottom: k(1),
            bar_highlight: k(2),
            bar_edge: k(3),
            control_top: k(4),
            control_bottom: k(5),
            control_border: k(6),
            control_text: k(7),
            control_emboss: k(8),
            pressed_top: k(9),
            pressed_bottom: k(10),
            selected_top: k(11),
            selected_bottom: k(12),
            selected_text: k(13),
            selected_emboss: k(14),
            display_active: k(20),
            track_top: k(21),
            track_bottom: k(22),
            track_fill: k(23),
            playhead: k(24),
            knob_top: k(27),
            knob_bottom: k(28),
            knob_border: k(29),
            page_top: k(34),
            page_bottom: k(35),
            page_text: k(36),
            page_secondary: k(37),
            dark,
        })
    }
}

/// The kit's metrics for a touch target of `target` points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// `TargetSize()`: the least height and width of anything a finger taps.
    pub target: f32,
}

impl Metrics {
    pub fn new(target: f32) -> Self {
        Self { target: if target.is_finite() { target.clamp(24.0, 160.0) } else { 44.0 } }
    }

    /// The system font size the target was made from.
    pub fn font(&self) -> f32 {
        self.target / 3.75
    }

    /// A bar: one row of touch targets and a pixel either side.
    pub fn bar(&self) -> f32 {
        (self.target + 2.0).ceil()
    }

    /// `ControlHeight()`: the visible plate of a control inside its touch target.
    pub fn plate(&self) -> f32 {
        (self.font() * 2.6).ceil()
    }

    /// The bar's inset from the window's edges.
    pub fn inset(&self) -> f32 {
        (self.font() * 0.5).ceil()
    }

    /// The bold font of labels on plates.
    pub fn label_font(&self) -> FontId {
        FontId::proportional(self.font() * 1.08)
    }

    /// A title engraved into a bar.
    pub fn title_font(&self) -> FontId {
        FontId::proportional(self.font() * 1.3)
    }

    /// The width a window narrower than which is a phone: 18 targets (air/OS Mobile's rule; at
    /// the default 12 pt font a 720 pixel phone is 16 targets wide).
    pub fn phone_below(&self) -> f32 {
        self.target * 18.0
    }
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// The outline of a rounded rectangle, clockwise from the top left, `segments` per corner.
fn rounded_outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.clamp(0.0, rect.width().min(rect.height()) / 2.0);
    if r < 0.5 {
        return vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    const SEGMENTS: usize = 6;
    let corners = [
        (pos2(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2),
        (pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI),
    ];
    let mut points = Vec::with_capacity(4 * (SEGMENTS + 1));
    for (centre, start) in corners {
        for k in 0..=SEGMENTS {
            let a = start + std::f32::consts::FRAC_PI_2 * k as f32 / SEGMENTS as f32;
            points.push(centre + vec2(a.cos(), a.sin()) * r);
        }
    }
    points
}

/// Fills the convex outline `points` with a vertical gradient from `top` to `bottom` over `rect`.
fn fill_convex_gradient(painter: &Painter, points: &[Pos2], rect: Rect, top: Color32, bottom: Color32) {
    if points.len() < 3 {
        return;
    }
    let mut mesh = Mesh::default();
    let colour = |p: Pos2| lerp(top, bottom, (p.y - rect.top()) / rect.height().max(1.0));
    let centre = rect.center();
    mesh.vertices.push(Vertex { pos: centre, uv: WHITE_UV, color: colour(centre) });
    for &p in points {
        mesh.vertices.push(Vertex { pos: p, uv: WHITE_UV, color: colour(p) });
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]);
    }
    painter.add(Shape::mesh(mesh));
}

/// A rectangle (rounded by `radius`) filled with a vertical gradient (`FillGradient`).
pub fn fill_gradient(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    fill_convex_gradient(painter, &rounded_outline(rect, radius), rect, top, bottom);
}

/// A brushed metal bar (`MetalBar`): the gradient, a highlight along the edge away from the
/// content and the dark edge towards it (`bottom_bar`: the content is above).
pub fn bar(painter: &Painter, rect: Rect, skin: &Skin, bottom_bar: bool) {
    fill_gradient(painter, rect, 0.0, skin.bar_top, skin.bar_bottom);
    let (light, dark) = if bottom_bar {
        (rect.top() + 1.5, rect.top() + 0.5)
    } else {
        (rect.top() + 0.5, rect.bottom() - 0.5)
    };
    painter.hline(rect.x_range(), light, Stroke::new(1.0, skin.bar_highlight));
    painter.hline(rect.x_range(), dark, Stroke::new(1.0, skin.bar_edge));
    // The brushing: faint horizontal streaks.
    let streak = if skin.dark { Color32::from_white_alpha(5) } else { Color32::from_white_alpha(28) };
    let mut y = rect.top() + 3.0;
    let mut k = 0u32;
    while y < rect.bottom() - 2.0 {
        if k % 3 != 1 {
            painter.hline(rect.x_range(), y, Stroke::new(0.5, streak));
        }
        y += 2.0;
        k += 1;
    }
}

/// Text cut into the material (`DrawEngraved`): the emboss a pixel below, then the text.
pub fn engraved(painter: &Painter, at: Pos2, align: Align2, text: &str, font: FontId, colour: Color32, emboss: Color32) -> Rect {
    painter.text(at + vec2(0.0, 1.0), align, text, font.clone(), emboss);
    painter.text(at, align, text, font, colour)
}

#[allow(clippy::too_many_arguments)]
/// Text cut into the material, shortened with "…" to fit `width`.
pub fn engraved_fit(painter: &Painter, at: Pos2, align: Align2, text: &str, font: FontId, colour: Color32, emboss: Color32, width: f32) -> Rect {
    let fits = |s: &str| painter.layout_no_wrap(s.to_string(), font.clone(), colour).size().x <= width;
    if fits(text) {
        return engraved(painter, at, align, text, font, colour, emboss);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let s: String = chars[..n].iter().collect::<String>() + "…";
        if fits(&s) {
            return engraved(painter, at, align, &s, font, colour, emboss);
        }
    }
    engraved(painter, at, align, "…", font, colour, emboss)
}

/// The shape of a plate: a rounded button, a pill, or a back button pointed on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape2 {
    Rounded,
    Pill,
    Back,
    /// A glyph cut into the bar with no plate, which glows while pressed (`B_PLAIN_BUTTON`).
    Plain,
}

/// The visible plate of a control in the touch area `rect`.
pub fn plate_rect(rect: Rect, m: &Metrics) -> Rect {
    Rect::from_center_size(rect.center(), vec2(rect.width(), m.plate().min(rect.height())))
}

/// A glossy plate (`DrawPlate`): border, gradient face and a light line along its top.
pub fn plate(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32, skin: &Skin) {
    fill_gradient(painter, rect.translate(vec2(0.0, 1.0)), radius, skin.control_emboss, skin.control_emboss);
    fill_gradient(painter, rect, radius, skin.control_border, skin.control_border);
    let face = rect.shrink(1.0);
    fill_gradient(painter, face, (radius - 1.0).max(0.0), top, bottom);
    let gloss = if skin.dark { Color32::from_white_alpha(30) } else { Color32::from_white_alpha(150) };
    painter.hline((face.left() + radius * 0.6)..=(face.right() - radius * 0.6), face.top() + 0.5, Stroke::new(1.0, gloss));
}

fn back_outline(rect: Rect, point: f32, radius: f32) -> Vec<Pos2> {
    let mut pts = Vec::new();
    let r = radius.min(rect.height() / 2.0);
    let mid = rect.center().y;
    pts.push(pos2(rect.left(), mid));
    pts.push(pos2(rect.left() + point, rect.top()));
    // The rounded right end.
    const SEGMENTS: usize = 5;
    let tr = pos2(rect.right() - r, rect.top() + r);
    for k in 0..=SEGMENTS {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_2 * k as f32 / SEGMENTS as f32;
        pts.push(tr + vec2(a.cos(), a.sin()) * r);
    }
    let br = pos2(rect.right() - r, rect.bottom() - r);
    for k in 0..=SEGMENTS {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 / SEGMENTS as f32;
        pts.push(br + vec2(a.cos(), a.sin()) * r);
    }
    pts.push(pos2(rect.left() + point, rect.bottom()));
    pts
}

/// What a button shows: a label, a glyph painted by the caller, or both.
pub struct Face<'a> {
    pub label: Option<&'a str>,
    pub glyph: Option<&'a dyn Fn(&Ui, Rect, Color32)>,
}

impl<'a> Face<'a> {
    pub fn label(label: &'a str) -> Self {
        Self { label: Some(label), glyph: None }
    }

    pub fn glyph(glyph: &'a dyn Fn(&Ui, Rect, Color32)) -> Self {
        Self { label: None, glyph: Some(glyph) }
    }
}

/// The width a button of `face` and `shape` wants.
pub fn button_width(ui: &Ui, face: &Face<'_>, shape: Shape2, m: &Metrics) -> f32 {
    let text = face.label.map_or(0.0, |l| ui.painter().layout_no_wrap(l.to_string(), m.label_font(), Color32::WHITE).size().x);
    let glyph = if face.glyph.is_some() { m.plate() * 0.66 } else { 0.0 };
    let gap = if face.label.is_some() && face.glyph.is_some() { glyph * 0.4 } else { 0.0 };
    let pad = match shape {
        Shape2::Plain => m.font() * 0.6,
        Shape2::Back => m.font() * 1.8,
        _ => m.font() * 1.6,
    };
    (text + glyph + gap + pad).max(m.target).ceil()
}

#[allow(clippy::too_many_arguments)]
/// A `MetalButton` in the touch area `rect`: `highlighted` keeps the pressed look (a mode that is
/// on); `enabled` false greys it and ignores taps.
pub fn button(ui: &mut Ui, rect: Rect, id: egui::Id, face: &Face<'_>, shape: Shape2, skin: &Skin, m: &Metrics, highlighted: bool, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    let painter = ui.painter_at(rect.expand(2.0));
    let down = (resp.is_pointer_button_down_on() && enabled) || (highlighted && shape != Shape2::Plain);
    let (top, bottom) = if down { (skin.pressed_top, skin.pressed_bottom) } else { (skin.control_top, skin.control_bottom) };
    let p = plate_rect(rect, m);
    let mut content = p;
    match shape {
        Shape2::Plain => {
            if resp.is_pointer_button_down_on() && enabled {
                let r = p.height() * 0.62;
                for i in (1..=4).rev() {
                    painter.circle_filled(p.center(), r * i as f32 / 4.0, Color32::from_white_alpha(if skin.dark { 22 } else { 40 }));
                }
            }
        }
        Shape2::Back => {
            let point = (p.height() * 0.3).floor();
            let radius = (p.height() / 6.0).ceil();
            let outline = back_outline(p.translate(vec2(0.0, 1.0)), point, radius);
            fill_convex_gradient(&painter, &outline, p, skin.control_emboss, skin.control_emboss);
            let outline = back_outline(p, point, radius);
            fill_convex_gradient(&painter, &outline, p, skin.control_border, skin.control_border);
            let face_rect = p.shrink(1.0);
            let inner = back_outline(face_rect, point - 0.5, (radius - 1.0).max(0.0));
            fill_convex_gradient(&painter, &inner, face_rect, top, bottom);
            content.min.x += point;
        }
        Shape2::Rounded | Shape2::Pill => {
            let radius = if shape == Shape2::Pill { p.height() / 2.0 } else { (p.height() / 6.0).ceil() };
            plate(&painter, p, radius, top, bottom, skin);
        }
    }
    let mut text = skin.control_text;
    if !enabled {
        text = text.gamma_multiply(0.35);
    }
    let glyph_colour = if shape == Shape2::Plain && highlighted { skin.display_active } else { text };
    let glyph_size = (p.height() * if shape == Shape2::Plain { 0.66 } else { 0.5 }).floor();
    let label_w = face.label.map_or(0.0, |l| painter.layout_no_wrap(l.to_string(), m.label_font(), text).size().x);
    let mut x = content.center().x;
    if let Some(glyph) = face.glyph {
        let total = glyph_size + if face.label.is_some() { glyph_size * 0.4 + label_w } else { 0.0 };
        let left = (content.center().x - total / 2.0).floor();
        let bx = Rect::from_min_size(pos2(left, (p.center().y - glyph_size / 2.0).floor()), Vec2::splat(glyph_size));
        glyph(ui, bx.translate(vec2(0.0, 1.0)), skin.control_emboss);
        glyph(ui, bx, glyph_colour);
        x = bx.right() + glyph_size * 0.4 + label_w / 2.0;
    }
    if let Some(label) = face.label {
        let width = content.width() - m.font();
        engraved_fit(&painter, pos2(x, p.center().y), Align2::CENTER_CENTER, label, m.label_font(), text, skin.control_emboss, width);
    }
    resp
}

/// One segment of a [`segmented`] control.
pub struct Segment<'a> {
    pub face: Face<'a>,
    pub enabled: bool,
}

#[allow(clippy::too_many_arguments)]
/// A `SegmentedControl` in `rect` with its segments sharing the width: `selected` lit, a tap
/// answers the segment's index.
pub fn segmented(ui: &mut Ui, rect: Rect, id: egui::Id, segments: &[Segment<'_>], selected: Option<usize>, skin: &Skin, m: &Metrics) -> Option<usize> {
    if segments.is_empty() {
        return None;
    }
    let p = plate_rect(rect, m);
    let radius = (p.height() / 6.0).ceil();
    let painter = ui.painter_at(rect.expand(2.0));
    plate(&painter, p, radius, skin.control_top, skin.control_bottom, skin);
    let w = p.width() / segments.len() as f32;
    let mut clicked = None;
    for (i, seg) in segments.iter().enumerate() {
        let cell = Rect::from_min_max(pos2(p.left() + w * i as f32, rect.top()), pos2(p.left() + w * (i + 1) as f32, rect.bottom()));
        let face = Rect::from_min_max(pos2(cell.left(), p.top() + 1.0), pos2(cell.right(), p.bottom() - 1.0));
        let resp = ui.interact(cell, id.with(i), if seg.enabled { Sense::click() } else { Sense::hover() });
        let lit = selected == Some(i);
        let down = resp.is_pointer_button_down_on() && seg.enabled;
        if lit || down {
            let r = egui::CornerRadius {
                nw: if i == 0 { radius as u8 } else { 0 },
                sw: if i == 0 { radius as u8 } else { 0 },
                ne: if i + 1 == segments.len() { radius as u8 } else { 0 },
                se: if i + 1 == segments.len() { radius as u8 } else { 0 },
            };
            let (top, bottom) = if lit { (skin.selected_top, skin.selected_bottom) } else { (skin.pressed_top, skin.pressed_bottom) };
            let face_rect = face.shrink2(vec2(if i == 0 { 1.0 } else { 0.0 }, 0.0));
            // A gradient with rounded outer corners: a mesh for the face, then corner tidying.
            if r == egui::CornerRadius::ZERO {
                fill_gradient(&painter, face_rect, 0.0, top, bottom);
            } else {
                fill_gradient(&painter, face_rect, radius - 1.0, top, bottom);
                // Square the inner side again.
                let half = face_rect.width() / 2.0;
                let inner = if i == 0 {
                    Rect::from_min_max(pos2(face_rect.right() - half, face_rect.top()), face_rect.max)
                } else {
                    Rect::from_min_max(face_rect.min, pos2(face_rect.left() + half, face_rect.bottom()))
                };
                fill_gradient(&painter, inner, 0.0, top, bottom);
            }
        }
        if i > 0 {
            painter.vline(cell.left(), p.top() + 1.0..=p.bottom() - 1.0, Stroke::new(1.0, skin.control_border));
        }
        let (text, emboss) = if lit { (skin.selected_text, skin.selected_emboss) } else { (skin.control_text, skin.control_emboss) };
        let text = if seg.enabled { text } else { text.gamma_multiply(0.35) };
        let glyph_size = (p.height() * 0.5).floor();
        let label_w = seg.face.label.map_or(0.0, |l| painter.layout_no_wrap(l.to_string(), m.label_font(), text).size().x);
        let mut x = face.center().x;
        if let Some(glyph) = seg.face.glyph {
            let total = glyph_size + if seg.face.label.is_some() { glyph_size * 0.4 + label_w } else { 0.0 };
            let left = (face.center().x - total / 2.0).floor();
            let bx = Rect::from_min_size(pos2(left, (face.center().y - glyph_size / 2.0).floor()), Vec2::splat(glyph_size));
            glyph(ui, bx.translate(vec2(0.0, 1.0)), emboss);
            glyph(ui, bx, text);
            x = bx.right() + glyph_size * 0.4 + label_w / 2.0;
        }
        if let Some(label) = seg.face.label {
            engraved_fit(&painter, pos2(x, face.center().y), Align2::CENTER_CENTER, label, m.label_font(), text, emboss, face.width() - 4.0);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// The paper of a page (`DrawPage`), lit from above.
pub fn page(painter: &Painter, rect: Rect, skin: &Skin) {
    fill_gradient(painter, rect, 0.0, skin.page_top, skin.page_bottom);
}

/// A sheet's slab: the rounded top of a bottom sheet (`top_only`) or a side column's edge, with a
/// grabber on a bottom sheet.
pub fn sheet(painter: &Painter, rect: Rect, skin: &Skin, radius: f32, bottom_sheet: bool) {
    let shadow = Color32::from_black_alpha(if skin.dark { 120 } else { 70 });
    if bottom_sheet {
        for k in 1..=6 {
            let r = rect.translate(vec2(0.0, -(k as f32)));
            painter.rect_filled(r, radius, Color32::from_black_alpha(((shadow.a() as f32) / (k as f32 * 3.0)) as u8));
        }
        let outline = rounded_outline(Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() + radius * 2.0)), radius);
        fill_convex_gradient(painter, &outline, rect, skin.page_top, skin.page_bottom);
        let grab = Rect::from_center_size(pos2(rect.center().x, rect.top() + radius * 0.6), vec2(radius * 3.0, 5.0));
        painter.rect_filled(grab, 2.5, skin.page_secondary.gamma_multiply(0.6));
    } else {
        page(painter, rect, skin);
        painter.vline(rect.left() + 0.5, rect.y_range(), Stroke::new(1.0, skin.bar_edge));
    }
}

/// A grouped table row's plate on a page (`TableView` grouped look): white rounded cells.
pub fn row_group(painter: &Painter, rect: Rect, skin: &Skin, radius: f32) {
    let fill = if skin.dark { Color32::from_gray(58) } else { Color32::WHITE };
    let border = if skin.dark { Color32::from_gray(20) } else { Color32::from_gray(190) };
    painter.rect_filled(rect.translate(vec2(0.0, 1.0)), radius, if skin.dark { Color32::from_white_alpha(10) } else { Color32::from_white_alpha(200) });
    painter.rect_filled(rect, radius, border);
    painter.rect_filled(rect.shrink(1.0), (radius - 1.0).max(0.0), fill);
}

/// A row's text colours on a grouped table: title and detail.
pub fn row_text(skin: &Skin) -> (Color32, Color32) {
    if skin.dark { (Color32::from_gray(236), Color32::from_gray(160)) } else { (Color32::from_gray(20), Color32::from_gray(110)) }
}

/// Glyphs drawn as vectors, for the bars (Mobile Kit's `DrawGlyph` set where the app has no icon).
pub mod glyph {
    use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

    fn w(rect: Rect) -> f32 {
        (rect.height() * 0.12).max(1.5)
    }

    /// ⋯ (`B_GLYPH_MORE`).
    pub fn more(p: &Painter, rect: Rect, colour: Color32) {
        let r = rect.height() * 0.1;
        for k in [-1.0, 0.0, 1.0] {
            p.circle_filled(rect.center() + vec2(k * rect.width() * 0.32, 0.0), r, colour);
        }
    }

    /// + (`B_GLYPH_ADD`).
    pub fn add(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect), colour);
        let c = rect.center();
        let h = rect.height() * 0.4;
        p.line_segment([c - vec2(h, 0.0), c + vec2(h, 0.0)], s);
        p.line_segment([c - vec2(0.0, h), c + vec2(0.0, h)], s);
    }

    /// −.
    pub fn minus(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let h = rect.height() * 0.4;
        p.line_segment([c - vec2(h, 0.0), c + vec2(h, 0.0)], Stroke::new(w(rect), colour));
    }

    /// An arrow bent back (Undo), or forward when `redo`.
    pub fn undo(p: &Painter, rect: Rect, colour: Color32, redo: bool) {
        let s = Stroke::new(w(rect), colour);
        let c = rect.center() + vec2(0.0, rect.height() * 0.08);
        let r = rect.height() * 0.3;
        let flip = if redo { -1.0 } else { 1.0 };
        let mut pts = Vec::new();
        for k in 0..=12 {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 12.0;
            pts.push(c + vec2(a.cos() * r * flip, a.sin() * r));
        }
        let start = pos2(c.x - flip * r * 0.4, c.y - r);
        pts.insert(0, start);
        let end = pts[pts.len() - 1];
        pts.push(pos2(end.x - flip * r * 0.9, end.y));
        p.add(Shape::line(pts, s));
        let tip = start + vec2(-flip * r * 0.35, 0.0);
        let h = r * 0.55;
        p.add(Shape::convex_polygon(vec![tip, tip + vec2(flip * h, -h), tip + vec2(flip * h, h)], colour, Stroke::NONE));
    }

    /// ‹ (`B_GLYPH_ARROW_BACK`), › when `forward`.
    pub fn chevron(p: &Painter, rect: Rect, colour: Color32, forward: bool) {
        let c = rect.center();
        let h = rect.height() * 0.32;
        let f = if forward { 1.0 } else { -1.0 };
        p.add(Shape::line(vec![c + vec2(-f * h * 0.5, -h), c + vec2(f * h * 0.5, 0.0), c + vec2(-f * h * 0.5, h)], Stroke::new(w(rect), colour)));
    }

    /// ▶ (`B_GLYPH_PLAY`).
    pub fn play(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let h = rect.height() * 0.38;
        p.add(Shape::convex_polygon(vec![c + vec2(-h * 0.75, -h), c + vec2(h, 0.0), c + vec2(-h * 0.75, h)], colour, Stroke::NONE));
    }

    /// ❚❚ (`B_GLYPH_PAUSE`).
    pub fn pause(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let h = rect.height() * 0.36;
        for x in [-h * 0.5, h * 0.5] {
            p.rect_filled(Rect::from_center_size(c + vec2(x, 0.0), vec2(h * 0.55, h * 2.0)), 1.0, colour);
        }
    }

    /// |◀ or ▶| (`B_GLYPH_PREVIOUS` / `NEXT`).
    pub fn skip(p: &Painter, rect: Rect, colour: Color32, forward: bool) {
        let c = rect.center();
        let h = rect.height() * 0.32;
        let f = if forward { 1.0 } else { -1.0 };
        p.add(Shape::convex_polygon(vec![c + vec2(-f * h, -h), c + vec2(f * h * 0.6, 0.0), c + vec2(-f * h, h)], colour, Stroke::NONE));
        p.rect_filled(Rect::from_center_size(c + vec2(f * h * 0.85, 0.0), vec2(h * 0.35, h * 2.0)), 0.0, colour);
    }

    /// A stack of sheets (layers).
    pub fn layers(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.9, colour);
        let c = rect.center();
        let hw = rect.width() * 0.42;
        let hh = rect.height() * 0.2;
        for (k, dy) in [-0.22f32, 0.0, 0.22].iter().enumerate() {
            let m = c + vec2(0.0, dy * rect.height());
            let pts = vec![m + vec2(0.0, -hh), m + vec2(hw, 0.0), m + vec2(0.0, hh), m + vec2(-hw, 0.0)];
            if k == 0 {
                p.add(Shape::convex_polygon(pts, colour.gamma_multiply(0.35), s));
            } else {
                p.add(Shape::closed_line(pts, s));
            }
        }
    }

    /// Three sliders (parameters, the inspector).
    pub fn sliders(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.8, colour);
        let l = rect.left() + rect.width() * 0.1;
        let r = rect.right() - rect.width() * 0.1;
        for (k, t) in [0.3f32, 0.7, 0.45].iter().enumerate() {
            let y = rect.top() + rect.height() * (0.22 + 0.28 * k as f32);
            p.line_segment([pos2(l, y), pos2(r, y)], s);
            p.circle_filled(pos2(l + (r - l) * t, y), rect.height() * 0.1, colour);
        }
    }

    /// A colour wheel (the colour picker).
    pub fn colour_wheel(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let r = rect.height() * 0.42;
        let hues = [
            Color32::from_rgb(235, 64, 52),
            Color32::from_rgb(245, 166, 35),
            Color32::from_rgb(248, 231, 28),
            Color32::from_rgb(76, 175, 80),
            Color32::from_rgb(33, 150, 243),
            Color32::from_rgb(156, 39, 176),
        ];
        // Tinted by `colour`'s alpha, so the emboss pass draws a shadow, not the wheel.
        let shadow = colour.r() == colour.g() && colour.g() == colour.b() && colour.a() < 255;
        for (k, hue) in hues.iter().enumerate() {
            let a0 = std::f32::consts::TAU * k as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
            let a1 = a0 + std::f32::consts::TAU / 6.0;
            let mut pts: Vec<Pos2> = vec![c];
            for j in 0..=4 {
                let a = a0 + (a1 - a0) * j as f32 / 4.0;
                pts.push(c + vec2(a.cos(), a.sin()) * r);
            }
            p.add(Shape::convex_polygon(pts, if shadow { colour } else { *hue }, Stroke::NONE));
        }
        p.circle_stroke(c, r, Stroke::new(1.0, if shadow { colour } else { Color32::from_black_alpha(90) }));
    }

    /// A folder (`B_GLYPH_FOLDER`).
    pub fn folder(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.85, colour);
        let r = rect.shrink2(vec2(rect.width() * 0.08, rect.height() * 0.18));
        let tab = r.left() + r.width() * 0.4;
        p.add(Shape::closed_line(
            vec![
                r.left_bottom(),
                pos2(r.left(), r.top()),
                pos2(tab - 3.0, r.top()),
                pos2(tab, r.top() + r.height() * 0.18),
                pos2(r.right(), r.top() + r.height() * 0.18),
                r.right_bottom(),
            ],
            s,
        ));
    }

    /// A magnifier with + or − (zoom).
    pub fn zoom(p: &Painter, rect: Rect, colour: Color32, zoom_in: bool) {
        let s = Stroke::new(w(rect) * 0.9, colour);
        let c = rect.center() - vec2(rect.width() * 0.08, rect.height() * 0.08);
        let r = rect.height() * 0.28;
        p.circle_stroke(c, r, s);
        p.line_segment([c + vec2(r * 0.72, r * 0.72), c + vec2(r * 1.6, r * 1.6)], Stroke::new(w(rect) * 1.2, colour));
        let h = r * 0.5;
        p.line_segment([c - vec2(h, 0.0), c + vec2(h, 0.0)], s);
        if zoom_in {
            p.line_segment([c - vec2(0.0, h), c + vec2(0.0, h)], s);
        }
    }

    /// Four corners (fit to the screen).
    pub fn fit(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.9, colour);
        let r = rect.shrink(rect.width() * 0.16);
        let k = r.width() * 0.3;
        for (corner, dx, dy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.right_bottom(), -1.0, -1.0), (r.left_bottom(), 1.0, -1.0)] {
            p.add(Shape::line(vec![corner + vec2(dx * k, 0.0), corner, corner + vec2(0.0, dy * k)], s));
        }
    }

    /// A tick (`B_GLYPH_CHECK`).
    pub fn check(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let h = rect.height() * 0.3;
        p.add(Shape::line(vec![c + vec2(-h, 0.0), c + vec2(-h * 0.3, h * 0.7), c + vec2(h, -h * 0.8)], Stroke::new(w(rect), colour)));
    }

    /// A film frame with a star (effects).
    pub fn effects(p: &Painter, rect: Rect, colour: Color32) {
        let c = rect.center();
        let r = rect.height() * 0.4;
        let mut pts = Vec::new();
        for k in 0..10 {
            let a = std::f32::consts::TAU * k as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
            let rr = if k % 2 == 0 { r } else { r * 0.45 };
            pts.push(c + vec2(a.cos(), a.sin()) * rr);
        }
        p.add(Shape::closed_line(pts, Stroke::new(w(rect) * 0.8, colour)));
        p.circle_filled(c, r * 0.18, colour);
    }

    /// Lines of a list (a timeline, a project's items).
    pub fn list(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.85, colour);
        for k in 0..3 {
            let y = rect.top() + rect.height() * (0.25 + 0.25 * k as f32);
            p.circle_filled(pos2(rect.left() + rect.width() * 0.15, y), rect.height() * 0.06, colour);
            p.line_segment([pos2(rect.left() + rect.width() * 0.3, y), pos2(rect.right() - rect.width() * 0.08, y)], s);
        }
    }

    /// A document page.
    pub fn document(p: &Painter, rect: Rect, colour: Color32) {
        let s = Stroke::new(w(rect) * 0.8, colour);
        let r = Rect::from_center_size(rect.center(), vec2(rect.width() * 0.62, rect.height() * 0.82));
        let fold = r.width() * 0.3;
        p.add(Shape::closed_line(vec![r.left_top(), pos2(r.right() - fold, r.top()), pos2(r.right(), r.top() + fold), r.right_bottom(), r.left_bottom()], s));
    }

    /// The width of the stroke the glyphs use, for callers drawing their own.
    pub fn stroke_width(rect: Rect) -> f32 {
        w(rect)
    }

    /// The centre of `rect`.
    pub fn centre(rect: Rect) -> Pos2 {
        rect.center()
    }
}

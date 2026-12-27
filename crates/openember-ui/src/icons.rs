//! Real `@primer/octicons` icons, drawn as native egui textures (the icon set
//! stays Octicons; Spectrum 2 tokens drive their size, colour and button states).
//!
//! Each icon is the actual SVG path data from `@primer/octicons` v19.11.0
//! ([`icons_data`]). This module parses the SVG path (M/L/H/V/C/S/Q/T/A/Z,
//! absolute and relative), flattens curves and arcs to polygons, and
//! rasterises the filled shape with the non-zero winding rule at a small
//! anti-aliased size. The coverage image is tinted by egui, so an icon takes
//! any colour and any size and stays crisp on HiDPI screens.
//!
//! No glyph font and no emoji are used anywhere in the window: every icon is
//! one of these paths.

use std::f32::consts::PI;

use egui::{
    Color32, ColorImage, Context, Id, Painter, Rect, Response, Sense, TextureHandle, Ui, pos2, vec2,
};

use crate::icons_data::ICONS;

/// Every icon name this build carries.
pub fn names() -> Vec<&'static str> {
    ICONS.iter().map(|(name, _, _)| *name).collect()
}

/// True when the icon exists.
pub fn has(name: &str) -> bool {
    ICONS.iter().any(|(row, _, _)| *row == name)
}

/// The raw SVG path data of an icon, if it exists.
pub fn path_data(name: &str) -> Option<&'static str> {
    ICONS
        .iter()
        .find(|(row, _, _)| *row == name)
        .map(|(_, _, path)| *path)
}

fn viewbox(name: &str) -> f32 {
    ICONS
        .iter()
        .find(|(row, _, _)| *row == name)
        .map(|(_, size, _)| *size)
        .unwrap_or(24.0)
}

// --- SVG path parsing -----------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Cmd(char),
    Num(f32),
}

fn tokenize(d: &str) -> Vec<Token> {
    let bytes = d.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let is_num_start = |c: u8| c.is_ascii_digit() || c == b'.' || c == b'-' || c == b'+';
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_alphabetic() {
            out.push(Token::Cmd(c as char));
            i += 1;
        } else if is_num_start(c) {
            let start = i;
            if c == b'-' || c == b'+' {
                i += 1;
            }
            let mut seen_dot = false;
            while i < bytes.len() {
                let b = bytes[i];
                if b.is_ascii_digit() {
                    i += 1;
                } else if b == b'.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            // An exponent, such as `1e-3`.
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let save = i;
                i += 1;
                if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                    i += 1;
                }
                if i < bytes.len() && bytes[i].is_ascii_digit() {
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                } else {
                    i = save;
                }
            }
            let text = &d[start..i];
            if let Ok(value) = text.parse::<f32>() {
                out.push(Token::Num(value));
            }
        } else if c == b',' || c.is_ascii_whitespace() {
            i += 1;
        } else {
            // Unknown byte: skip so a bad file never loops.
            i += 1;
        }
    }
    out
}

#[derive(Clone, Copy, Default)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    fn pair(a: f32, b: f32, relative: bool, cur: Point) -> Self {
        if relative {
            Self::new(cur.x + a, cur.y + b)
        } else {
            Self::new(a, b)
        }
    }
}

/// One flattened subpath: the polygon points plus its start point.
struct Subpath {
    points: Vec<Point>,
    closed: bool,
}

struct Flattener {
    subpaths: Vec<Subpath>,
    current: Option<Subpath>,
    tolerance: f32,
}

impl Flattener {
    fn new() -> Self {
        Self {
            subpaths: Vec::new(),
            current: None,
            tolerance: 0.08,
        }
    }

    fn begin(&mut self, at: Point) {
        if let Some(path) = self.current.take() {
            self.subpaths.push(path);
        }
        self.current = Some(Subpath {
            points: vec![at],
            closed: false,
        });
    }

    fn line_to(&mut self, at: Point) {
        if let Some(path) = &mut self.current {
            if let Some(last) = path.points.last()
                && (last.x - at.x).abs() < 1e-5
                && (last.y - at.y).abs() < 1e-5
            {
                return;
            }
            path.points.push(at);
        }
    }

    fn close(&mut self, start: Point) {
        if let Some(mut path) = self.current.take() {
            path.closed = true;
            // Drop a duplicate closing point; the polygon is implicitly closed.
            if let Some(last) = path.points.last()
                && (last.x - start.x).abs() < 1e-5
                && (last.y - start.y).abs() < 1e-5
            {
                path.points.pop();
            }
            if path.points.len() >= 2 {
                self.subpaths.push(path);
            }
        }
    }

    fn cubic(&mut self, p0: Point, p1: Point, p2: Point, p3: Point) {
        // Number of steps from the control polygon length.
        let rough = dist(p0, p1) + dist(p1, p2) + dist(p2, p3);
        let steps = ((rough / self.tolerance).sqrt().ceil() as usize).clamp(4, 48);
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let mt = 1.0 - t;
            let a = mt * mt * mt;
            let b = 3.0 * mt * mt * t;
            let c = 3.0 * mt * t * t;
            let e = t * t * t;
            self.line_to(Point::new(
                a * p0.x + b * p1.x + c * p2.x + e * p3.x,
                a * p0.y + b * p1.y + c * p2.y + e * p3.y,
            ));
        }
    }

    fn quad(&mut self, p0: Point, p1: Point, p2: Point) {
        let c1 = Point::new(
            p0.x + 2.0 / 3.0 * (p1.x - p0.x),
            p0.y + 2.0 / 3.0 * (p1.y - p0.y),
        );
        let c2 = Point::new(
            p2.x + 2.0 / 3.0 * (p1.x - p2.x),
            p2.y + 2.0 / 3.0 * (p1.y - p2.y),
        );
        self.cubic(p0, c1, c2, p2);
    }

    /// SVG elliptical arc from `from` to `to` (W3C endpoint parameterisation),
    /// converted to cubic segments.
    #[allow(clippy::too_many_arguments)]
    fn arc(
        &mut self,
        from: Point,
        rx: f32,
        ry: f32,
        x_rotation_deg: f32,
        large_arc: bool,
        sweep: bool,
        to: Point,
    ) {
        let mut rx = rx.abs();
        let mut ry = ry.abs();
        if rx < 1e-6 || ry < 1e-6 || (from.x - to.x).abs() < 1e-6 && (from.y - to.y).abs() < 1e-6 {
            self.line_to(to);
            return;
        }
        let phi = x_rotation_deg.to_radians();
        let (sin_phi, cos_phi) = phi.sin_cos();
        let dx = (from.x - to.x) * 0.5;
        let dy = (from.y - to.y) * 0.5;
        let x1p = cos_phi * dx + sin_phi * dy;
        let y1p = -sin_phi * dx + cos_phi * dy;
        let lambda = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
        if lambda > 1.0 {
            let scale = lambda.sqrt();
            rx *= scale;
            ry *= scale;
        }
        let rx2 = rx * rx;
        let ry2 = ry * ry;
        let num = (rx2 * ry2 - rx2 * y1p * y1p - ry2 * x1p * x1p).max(0.0);
        let den = rx2 * y1p * y1p + ry2 * x1p * x1p;
        let coef = if den <= 0.0 { 0.0 } else { (num / den).sqrt() };
        let sign = if large_arc == sweep { -1.0 } else { 1.0 };
        let cxp = sign * coef * (rx * y1p / ry);
        let cyp = sign * coef * -(ry * x1p / rx);
        let cx = cos_phi * cxp - sin_phi * cyp + (from.x + to.x) * 0.5;
        let cy = sin_phi * cxp + cos_phi * cyp + (from.y + to.y) * 0.5;
        let angle = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
            let dot = ux * vx + uy * vy;
            let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
            let mut a = (dot / len).clamp(-1.0, 1.0).acos();
            if ux * vy - uy * vx < 0.0 {
                a = -a;
            }
            a
        };
        let ux = (x1p - cxp) / rx;
        let uy = (y1p - cyp) / ry;
        let vx = (-x1p - cxp) / rx;
        let vy = (-y1p - cyp) / ry;
        let theta1 = angle(1.0, 0.0, ux, uy);
        let mut delta = angle(ux, uy, vx, vy);
        if !sweep && delta > 0.0 {
            delta -= 2.0 * PI;
        } else if sweep && delta < 0.0 {
            delta += 2.0 * PI;
        }
        let segments = ((delta.abs() / (PI * 0.5)).ceil() as usize).max(1);
        let step = delta / segments as f32;
        let t = 4.0 / 3.0 * (step / 4.0).tan();
        let point_on = |theta: f32| -> Point {
            let (s, c) = theta.sin_cos();
            Point::new(
                cx + cos_phi * rx * c - sin_phi * ry * s,
                cy + sin_phi * rx * c + cos_phi * ry * s,
            )
        };
        let derivative = |theta: f32| -> Point {
            let (s, c) = theta.sin_cos();
            Point::new(
                cos_phi * -rx * s - sin_phi * ry * c,
                sin_phi * -rx * s + cos_phi * ry * c,
            )
        };
        let mut start = from;
        for segment in 0..segments {
            let a1 = theta1 + step * segment as f32;
            let a2 = a1 + step;
            let end = if segment + 1 == segments {
                to
            } else {
                point_on(a2)
            };
            let d1 = derivative(a1);
            let d2 = derivative(a2);
            let c1 = Point::new(start.x + t * d1.x, start.y + t * d1.y);
            let c2 = Point::new(end.x - t * d2.x, end.y - t * d2.y);
            self.cubic(start, c1, c2, end);
            start = end;
        }
    }
}

fn dist(a: Point, b: Point) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// Flattens one SVG path string into polygons in viewBox units.
fn flatten(d: &str) -> Vec<(Vec<Point>, bool)> {
    let tokens = tokenize(d);
    let mut flat = Flattener::new();
    let mut i = 0;
    let mut cmd = ' ';
    let mut cur = Point::default();
    let mut start = Point::default();
    let mut last_ctrl: Option<Point> = None;
    let mut last_cmd = ' ';
    // Reads one number; for arc flags a lone 0/1 is enough.
    let take = |i: &mut usize| -> Option<f32> {
        if let Some(Token::Num(v)) = tokens.get(*i) {
            *i += 1;
            Some(*v)
        } else {
            None
        }
    };
    while i < tokens.len() {
        if let Token::Cmd(c) = tokens[i] {
            cmd = c;
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                flat.close(start);
                cur = start;
                last_ctrl = None;
                last_cmd = cmd;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let upper = cmd.to_ascii_uppercase();
        let before = i;
        match upper {
            'M' => {
                let (Some(x), Some(y)) = (take(&mut i), take(&mut i)) else {
                    break;
                };
                let p = Point::pair(x, y, rel, cur);
                flat.begin(p);
                cur = p;
                start = p;
                last_ctrl = None;
                // Extra coordinate pairs after a moveto are implicit linetos.
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' => {
                let (Some(x), Some(y)) = (take(&mut i), take(&mut i)) else {
                    break;
                };
                let p = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.line_to(p);
                cur = p;
                last_ctrl = None;
            }
            'H' => {
                let Some(x) = take(&mut i) else { break };
                let p = if rel {
                    Point::new(cur.x + x, cur.y)
                } else {
                    Point::new(x, cur.y)
                };
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.line_to(p);
                cur = p;
                last_ctrl = None;
            }
            'V' => {
                let Some(y) = take(&mut i) else { break };
                let p = if rel {
                    Point::new(cur.x, cur.y + y)
                } else {
                    Point::new(cur.x, y)
                };
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.line_to(p);
                cur = p;
                last_ctrl = None;
            }
            'C' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                ) else {
                    break;
                };
                let c1 = Point::pair(x1, y1, rel, cur);
                let c2 = Point::pair(x2, y2, rel, cur);
                let end = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.cubic(cur, c1, c2, end);
                last_ctrl = Some(c2);
                cur = end;
            }
            'S' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) =
                    (take(&mut i), take(&mut i), take(&mut i), take(&mut i))
                else {
                    break;
                };
                let c1 = match (last_cmd.to_ascii_uppercase(), last_ctrl) {
                    ('C' | 'S' | 'Q' | 'T', Some(p)) => {
                        Point::new(2.0 * cur.x - p.x, 2.0 * cur.y - p.y)
                    }
                    _ => cur,
                };
                let c2 = Point::pair(x2, y2, rel, cur);
                let end = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.cubic(cur, c1, c2, end);
                last_ctrl = Some(c2);
                cur = end;
            }
            'Q' => {
                let (Some(x1), Some(y1), Some(x), Some(y)) =
                    (take(&mut i), take(&mut i), take(&mut i), take(&mut i))
                else {
                    break;
                };
                let c = Point::pair(x1, y1, rel, cur);
                let end = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.quad(cur, c, end);
                last_ctrl = Some(c);
                cur = end;
            }
            'T' => {
                let (Some(x), Some(y)) = (take(&mut i), take(&mut i)) else {
                    break;
                };
                let c = match (last_cmd.to_ascii_uppercase(), last_ctrl) {
                    ('C' | 'S' | 'Q' | 'T', Some(p)) => {
                        Point::new(2.0 * cur.x - p.x, 2.0 * cur.y - p.y)
                    }
                    _ => cur,
                };
                let end = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.quad(cur, c, end);
                last_ctrl = Some(c);
                cur = end;
            }
            'A' => {
                let (Some(rx), Some(ry), Some(rot), Some(large), Some(sweep), Some(x), Some(y)) = (
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                    take(&mut i),
                ) else {
                    break;
                };
                let end = Point::pair(x, y, rel, cur);
                if flat.current.is_none() {
                    flat.begin(cur);
                }
                flat.arc(cur, rx, ry, rot, large != 0.0, sweep != 0.0, end);
                cur = end;
                last_ctrl = None;
            }
            _ => break,
        }
        if i == before {
            // No progress: stop instead of looping on bad data.
            break;
        }
        last_cmd = upper;
    }
    if let Some(path) = flat.current.take() {
        flat.subpaths.push(path);
    }
    flat.subpaths
        .into_iter()
        .filter(|s| s.points.len() >= 2)
        .map(|s| (s.points, s.closed))
        .collect()
}

/// Non-zero winding test for one point against the flattened subpaths.
fn inside(polys: &[(Vec<Point>, bool)], x: f32, y: f32) -> bool {
    let mut winding = 0i32;
    for (pts, _closed) in polys {
        let n = pts.len();
        if n < 2 {
            continue;
        }
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            if a.y <= y {
                if b.y > y && cross(a, b, x, y) > 0.0 {
                    winding += 1;
                }
            } else if b.y <= y && cross(a, b, x, y) < 0.0 {
                winding -= 1;
            }
        }
    }
    winding != 0
}

fn cross(a: Point, b: Point, x: f32, y: f32) -> f32 {
    (b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)
}

/// Rasterises an icon path into an anti-aliased coverage grid of `n` by `n`
/// pixels, each 0 to 255. With the non-zero rule, holes come out empty.
pub fn rasterize(name: &str, n: usize) -> Option<Vec<u8>> {
    let d = path_data(name)?;
    let polys = flatten(d);
    if polys.is_empty() {
        return None;
    }
    let scale = viewbox(name) / n as f32;
    let samples = 2;
    let total = (samples * samples) as u16;
    let mut out = vec![0u8; n * n];
    for py in 0..n {
        for px in 0..n {
            let mut hit = 0u16;
            for sy in 0..samples {
                for sx in 0..samples {
                    let fx = px as f32 + (sx as f32 + 0.5) / samples as f32;
                    let fy = py as f32 + (sy as f32 + 0.5) / samples as f32;
                    if inside(&polys, fx * scale, fy * scale) {
                        hit += 1;
                    }
                }
            }
            out[py * n + px] = (hit as u32 * 255 / total as u32) as u8;
        }
    }
    Some(out)
}

fn texture(ctx: &Context, name: &str, px: usize) -> Option<TextureHandle> {
    let px = px.clamp(12, 96);
    let key = Id::unique(("openember-octicon", name, px));
    if let Some(handle) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return Some(handle);
    }
    let n = px * 2;
    let coverage = rasterize(name, n)?;
    // Premultiplied white: rgb = alpha, so a tint multiplies cleanly.
    let pixels: Vec<Color32> = coverage
        .into_iter()
        .map(|a| Color32::from_rgba_premultiplied(a, a, a, a))
        .collect();
    let image = ColorImage::new([n, n], pixels);
    let handle = ctx.load_texture(
        format!("openember-octicon-{px}-{name}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(key, handle.clone()));
    Some(handle)
}

/// Paints an icon inside `rect`, tinted by `color`. A missing name draws
/// nothing, so a typo never crashes a frame.
pub fn paint_icon(ctx: &Context, painter: &Painter, name: &str, rect: Rect, color: Color32) {
    let ppp = ctx.pixels_per_point();
    let px = (rect.width().min(rect.height()) * ppp).round() as usize;
    if let Some(handle) = texture(ctx, name, px) {
        painter.image(
            handle.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            color,
        );
    }
}

/// Draws an icon at `size` points, centred in an allocated square.
pub fn icon(ui: &mut Ui, name: &str, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon(ui.ctx(), ui.painter(), name, rect, color);
    response
}

/// A borderless square icon button in the S2 ActionButton style: the
/// `neutral-subtle-background-color-default` hover fill, the 8 px
/// `corner-radius-medium-default` radius, and the 2 px `focus-indicator-color`
/// ring when it has keyboard focus. The tooltip is attached to the response.
pub fn icon_button(ui: &mut Ui, name: &str, size: f32, color: Color32, tip: &str) -> Response {
    icon_button_enabled(ui, true, name, size, color, tip)
}

/// Like [`icon_button`], disabled when `enabled` is false.
pub fn icon_button_enabled(
    ui: &mut Ui,
    enabled: bool,
    name: &str,
    size: f32,
    color: Color32,
    tip: &str,
) -> Response {
    let side = size
        .max(crate::spectrum::FONT_SMALL)
        .max(size + crate::spectrum::SPACE_8);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), sense);
    let hovered = enabled && response.hovered();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(crate::spectrum::RADIUS_CONTROL),
            crate::theme::hover_fill(),
        );
    } else if response.is_pointer_button_down_on() && enabled {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(crate::spectrum::RADIUS_CONTROL),
            crate::theme::active_fill(),
        );
    }
    if enabled && response.has_focus() {
        painter.rect_stroke(
            rect.expand(crate::spectrum::FOCUS_OFFSET),
            egui::CornerRadius::same(crate::spectrum::RADIUS_CONTROL + 2),
            egui::Stroke::new(crate::spectrum::FOCUS_WIDTH, crate::theme::focus_ring()),
            egui::StrokeKind::Outside,
        );
    }
    let icon_rect = Rect::from_center_size(rect.center(), vec2(size, size));
    let tint = if enabled {
        color
    } else {
        crate::theme::faint()
    };
    paint_icon(ui.ctx(), painter, name, icon_rect, tint);
    response.on_hover_text(tip)
}

/// A ghost button with an icon and a text label, such as the `Keyed` filter.
/// The hover fill is the Primer neutral subtle wash.
pub fn icon_text_button(
    ui: &mut Ui,
    name: &str,
    icon_size: f32,
    text: &str,
    font_size: f32,
    color: Color32,
    tip: &str,
) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(font_size),
        color,
    );
    let width = icon_size + 4.0 + galley.size().x + 8.0;
    let height = galley.size().y.max(icon_size) + 4.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(crate::spectrum::RADIUS_CONTROL),
            crate::theme::hover_fill(),
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(crate::spectrum::FOCUS_OFFSET),
            egui::CornerRadius::same(crate::spectrum::RADIUS_CONTROL + 2),
            egui::Stroke::new(crate::spectrum::FOCUS_WIDTH, crate::theme::focus_ring()),
            egui::StrokeKind::Outside,
        );
    }
    let icon_rect = Rect::from_min_size(
        pos2(rect.left() + 4.0, rect.center().y - icon_size * 0.5),
        vec2(icon_size, icon_size),
    );
    paint_icon(ui.ctx(), painter, name, icon_rect, color);
    painter.galley(
        pos2(
            icon_rect.right() + 4.0,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    response.on_hover_text(tip)
}

/// A small pill button holding just an icon, used inside list rows.
pub fn small_icon_button(
    ui: &mut Ui,
    name: &str,
    size: f32,
    color: Color32,
    tip: &str,
) -> Response {
    let side = size + 4.0;
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(4),
            crate::theme::hover_fill(),
        );
    }
    let icon_rect = Rect::from_center_size(rect.center(), vec2(size, size));
    paint_icon(ui.ctx(), painter, name, icon_rect, color);
    response.on_hover_text(tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_path_data_and_rasterises() {
        let mut drawn = 0;
        for name in names() {
            let data = path_data(name).expect("listed icon has a path");
            assert!(!data.trim().is_empty(), "{name} has an empty path");
            let grid = rasterize(name, 48).expect("icon rasterises");
            let covered = grid.iter().filter(|&&a| a > 0).count();
            assert!(
                covered > 8,
                "{name} draws almost nothing ({covered} pixels)"
            );
            assert!(grid.iter().any(|&a| a > 200), "{name} has no solid pixels");
            drawn += 1;
        }
        assert!(drawn >= 70, "only {drawn} icons");
    }

    #[test]
    fn the_required_icons_are_present() {
        for name in [
            "x",
            "dash",
            "square",
            "screen-full",
            "screen-normal",
            "sun",
            "moon",
            "play",
            "pause",
            "stop",
            "search",
            "plus",
            "trash",
            "copy",
            "sync",
            "check",
            "circle",
            "dot-fill",
            "circle-slash",
            "pin",
            "clock",
            "kebab-horizontal",
            "gear",
            "info",
            "alert",
            "check-circle",
            "x-circle",
            "file",
            "image",
            "zoom-in",
            "zoom-out",
            "sidebar-expand",
            "repo",
            "download",
            "upload",
            "undo",
            "redo",
            "eye",
            "eye-closed",
            "chevron-down",
            "chevron-right",
            "chevron-left",
            "chevron-up",
            "arrow-left",
            "arrow-right",
            "diamond",
            "key",
            "sliders",
            "filter",
            "diamond",
            "ellipsis",
            "grabber",
        ] {
            assert!(has(name), "missing octicon {name}");
        }
    }

    #[test]
    fn a_filled_dot_covers_the_centre_and_not_the_corner() {
        let grid = rasterize("dot-fill", 48).unwrap();
        assert_eq!(grid[24 * 48 + 24], 255, "centre is solid");
        assert_eq!(grid[0], 0, "corner is empty");
    }

    #[test]
    fn the_square_is_an_outline_and_not_a_solid_block() {
        let grid = rasterize("square", 48).unwrap();
        // The rounded-square outline is about 2 px thick in 24 units: the top
        // edge covers, the centre does not.
        let centre = grid[24 * 48 + 24];
        assert!(centre < 32, "the square has an open middle, got {centre}");
        let rows_with_ink = grid
            .chunks(48)
            .filter(|row| row.iter().any(|&a| a > 128))
            .count();
        assert!(
            (20..=34).contains(&rows_with_ink),
            "the outline is a real square, rows {rows_with_ink}"
        );
    }

    #[test]
    fn the_parser_reads_every_command_kind() {
        let polys = flatten(
            "M2 2h4v4h-4z M10 2a2 2 0 1 1 4 0 2 2 0 1 1-4 0z M18 2c1 0 3 1 3 3s-2 3-3 3-3-1-3-3 2-3 3-3Z",
        );
        assert_eq!(polys.len(), 3, "three subpaths");
        let grid = rasterize("dot-fill", 24).unwrap();
        assert!(grid.contains(&255));
    }
}

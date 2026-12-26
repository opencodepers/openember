//! The graph minimap: the whole graph small, with a box for the part the canvas
//! shows. It reads the card geometry the canvas draws, so the map and the canvas
//! cannot drift.
//!
//! Every function is pure, so the maths is tested without a window.

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use openember_graph::Graph;

use crate::graph_canvas::layout::{View, card};

/// Corner size of the minimap, in points.
pub const SIZE: Vec2 = vec2(148.0, 96.0);
/// Room kept around the graph inside the map.
pub const PAD: f32 = 4.0;

/// Where the graph sits inside the map: a scale and an offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Map points per graph unit.
    pub scale: f32,
    /// Map offset of the graph origin.
    pub offset: Vec2,
}

impl Default for Fit {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: Vec2::ZERO,
        }
    }
}

/// The area every card covers, in graph space. An empty graph gives a unit box
/// at the origin.
pub fn bounds(graph: &Graph) -> Rect {
    let mut boxed: Option<Rect> = None;
    for node in graph.nodes() {
        let rect = card(node).rect;
        boxed = Some(match boxed {
            Some(current) => current.union(rect),
            None => rect,
        });
    }
    boxed.unwrap_or(Rect::from_min_size(Pos2::ZERO, vec2(1.0, 1.0)))
}

/// The fit that puts the whole graph inside `area`.
pub fn fit(graph_bounds: Rect, area: Rect) -> Fit {
    let inner = area.shrink(PAD);
    let span = graph_bounds.size().max(vec2(1.0, 1.0));
    let scale = (inner.width() / span.x)
        .min(inner.height() / span.y)
        .max(1.0e-4);
    let offset = inner.min.to_vec2() - graph_bounds.min.to_vec2() * scale
        + (inner.size() - span * scale) * 0.5;
    Fit { scale, offset }
}

/// A graph point, drawn in the map.
pub fn project(fit: Fit, point: Pos2) -> Pos2 {
    (point.to_vec2() * fit.scale + fit.offset).to_pos2()
}

/// A map point, back in graph space.
pub fn unproject(fit: Fit, point: Pos2) -> Pos2 {
    ((point.to_vec2() - fit.offset) / fit.scale).to_pos2()
}

/// The part of the graph the canvas shows, as a box in the map.
pub fn view_box(view: &View, canvas: Rect, fit: Fit) -> Rect {
    let low = view.graph(canvas, canvas.min);
    let high = view.graph(canvas, canvas.max);
    Rect::from_min_max(project(fit, low), project(fit, high))
}

/// Moves the view so a graph point sits in the middle of the canvas.
pub fn jump(view: &mut View, canvas: Rect, point: Pos2) {
    view.offset = canvas.size() * 0.5 - point.to_vec2() * view.zoom;
}

/// A click or a drag on the map: the graph point under the pointer, then the
/// view moves there.
pub fn click(view: &mut View, canvas: Rect, fit: Fit, pointer: Pos2) {
    jump(view, canvas, unproject(fit, pointer));
}

/// True when a graph point is inside the box the map shows.
#[cfg(test)]
pub fn in_view(view: &View, canvas: Rect, point: Pos2) -> bool {
    let graph = view.graph(canvas, point);
    let low = view.graph(canvas, canvas.min);
    let high = view.graph(canvas, canvas.max);
    Rect::from_two_pos(low, high).contains(graph)
}

/// The map rect for a canvas: the corner of the graph panel, inset by `gap`.
pub fn area(canvas: Rect, gap: f32) -> Rect {
    Rect::from_min_size(
        pos2(canvas.max.x - SIZE.x - gap, canvas.max.y - SIZE.y - gap),
        SIZE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Document;

    fn graph() -> Graph {
        let mut document = Document::default();
        if let Some(id) = document.graph.nodes().first().map(|node| node.id) {
            document.graph.set_position(id, [120.0, 90.0]);
        }
        document.graph
    }

    fn canvas() -> Rect {
        Rect::from_min_size(pos2(400.0, 100.0), vec2(800.0, 600.0))
    }

    #[test]
    fn a_graph_point_maps_into_the_map_and_back() {
        let canvas = minimap_area();
        let fit = fit(bounds(&graph()), canvas);
        for point in [pos2(0.0, 0.0), pos2(120.0, 90.0), pos2(-40.0, 300.0)] {
            let back = unproject(fit, project(fit, point));
            assert!(
                (back - point).length() < 1.0e-3,
                "{point} came back as {back}"
            );
        }
    }

    fn minimap_area() -> Rect {
        area(canvas(), 8.0)
    }

    #[test]
    fn the_whole_graph_fits_inside_the_map() {
        let graph = graph();
        let canvas = minimap_area();
        let fit = fit(bounds(&graph), canvas);
        for node in graph.nodes() {
            let rect = card(node).rect;
            for corner in [rect.min, rect.max] {
                let at = project(fit, corner);
                assert!(canvas.contains(at), "{at} is outside the map");
            }
        }
    }

    #[test]
    fn the_box_marks_the_visible_part_and_gets_smaller_with_zoom() {
        let canvas = canvas();
        let map = area(canvas, 8.0);
        let mut view = View::default();
        let fit = fit(bounds(&graph()), map);
        let wide = view_box(&view, canvas, fit);
        view.zoom = 2.0;
        let close = view_box(&view, canvas, fit);
        assert!(
            close.width() < wide.width() - 1.0,
            "the box shrinks when the view zooms in"
        );
        // The middle of the canvas sits inside the box.
        let middle = view.graph(canvas, canvas.center());
        assert!(in_view(&view, canvas, view.screen(canvas, middle)));
    }

    #[test]
    fn a_click_on_the_map_puts_that_point_in_the_middle() {
        let canvas = canvas();
        let map = area(canvas, 8.0);
        let fit = fit(bounds(&graph()), map);
        let target = pos2(120.0, 90.0);
        let mut view = View::default();
        click(&mut view, canvas, fit, project(fit, target));
        let middle = view.graph(canvas, canvas.center());
        assert!(
            (middle - target).length() < 1.0,
            "clicked {target}, the view centred on {middle}"
        );
        // A click on the box corner keeps the scale, only the offset moves.
        let zoom = view.zoom;
        click(&mut view, canvas, fit, map.min);
        assert_eq!(view.zoom, zoom);
    }

    #[test]
    fn a_drag_across_the_map_moves_the_view_without_changing_zoom() {
        let canvas = canvas();
        let map = area(canvas, 8.0);
        let fit = fit(bounds(&graph()), map);
        let mut view = View {
            zoom: 1.5,
            ..View::default()
        };
        let first = pos2(map.center().x - 20.0, map.center().y);
        let second = pos2(map.center().x + 20.0, map.center().y);
        click(&mut view, canvas, fit, first);
        let left = view.graph(canvas, canvas.center());
        click(&mut view, canvas, fit, second);
        let right = view.graph(canvas, canvas.center());
        assert!(right.x > left.x, "dragging right moves the view right");
        assert_eq!(view.zoom, 1.5, "dragging keeps the zoom");
        // The viewport box follows the view: a point at the canvas centre is
        // inside the box, and the box maps back to the visible corners.
        let shown = view_box(&view, canvas, fit);
        assert!(shown.contains(project(fit, right)));
        let low = unproject(fit, shown.min);
        let high = unproject(fit, shown.max);
        assert!((low.x - view.graph(canvas, canvas.min).x).abs() < 1.0e-3);
        assert!((high.x - view.graph(canvas, canvas.max).x).abs() < 1.0e-3);
    }

    #[test]
    fn an_empty_graph_gives_a_unit_box() {
        let empty = Graph::default();
        let boxed = bounds(&empty);
        assert_eq!(boxed.width(), 1.0);
        assert_eq!(boxed.height(), 1.0);
        // The map still draws without a division by zero.
        let fit = fit(boxed, minimap_area());
        assert!(fit.scale.is_finite() && fit.scale > 0.0);
    }
}

//! Drag-to-reorder list. Neighbors slide aside and a drop line marks the slot.

use egui::{vec2, Response, Sense, Shape, Ui, Widget};

use crate::foundation::motion::{painted_tokens, spring_f32};
use crate::foundation::spring::SpringState;

use super::number_flow::array_move;

const HANDLE_W: f32 = 24.0;
const ROW_PAD: f32 = 4.0;

#[derive(Clone, Copy)]
struct DragState {
    from: usize,
    hover: usize,
}

/// Per-row context passed to the caller's renderer.
#[derive(Clone, Copy, Debug)]
pub struct SortableRow {
    pub index: usize,
    pub dragging: bool,
}

/// Reorderable list. The caller renders each row and may edit the item.
/// Drag starts from the handle, so inputs and buttons inside a row keep
/// their own interaction. Row height follows the rendered content.
pub struct SortableList<'a, T, F> {
    items: &'a mut Vec<T>,
    row: F,
    chrome: bool,
}

struct PaintedRow {
    measure_y: f32,
    height: f32,
    fill_idx: egui::layers::ShapeIdx,
    layer: egui::LayerId,
}

impl<'a, T, F> SortableList<'a, T, F>
where
    F: FnMut(&mut Ui, SortableRow, &mut T),
{
    pub fn new(items: &'a mut Vec<T>, row: F) -> Self {
        Self {
            items,
            row,
            chrome: true,
        }
    }

    /// When false, the caller paints the row surface. The drag handle stays.
    pub fn chrome(mut self, chrome: bool) -> Self {
        self.chrome = chrome;
        self
    }

    fn paint(mut self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let min_row = tokens.size.control_md;
        let width = ui.available_width();
        let n = self.items.len();
        let origin = ui.next_widget_position();
        let list_id = ui.id().with("egui_skin_sortable");
        let drag_id = list_id.with("drag");
        let mut drag = ui.data(|d| d.get_temp::<DragState>(drag_id));

        let mut painted = Vec::with_capacity(n);
        let mut handle_resps = Vec::with_capacity(n);
        let mut y = origin.y;
        let clip = ui.clip_rect();
        for i in 0..n {
            let dragging = drag.map(|d| d.from) == Some(i);
            let row_id = list_id.with("row_layer").with(i);
            let row_layer = egui::LayerId::new(egui::Order::Middle, row_id);
            // Each row lives on its own layer so a later translation moves both
            // the painted row and the widget hit targets with it.
            let mut row_ui = ui.new_child(
                egui::UiBuilder::new()
                    .layer_id(row_layer)
                    .max_rect(ui.max_rect())
                    .layout(*ui.layout()),
            );
            row_ui.set_clip_rect(clip);
            let painter = row_ui.painter().with_clip_rect(clip);
            let fill_idx = painter.add(Shape::Noop);
            let stroke_idx = painter.add(Shape::Noop);
            let grip_idx = [
                painter.add(Shape::Noop),
                painter.add(Shape::Noop),
                painter.add(Shape::Noop),
            ];
            let height = paint_sort_content(
                &mut row_ui,
                ContentPaint {
                    origin: egui::pos2(origin.x, y),
                    width,
                    index: i,
                    dragging,
                    item: &mut self.items[i],
                    render: &mut self.row,
                    min_row,
                    layer: row_layer,
                },
            );
            set_row_chrome(
                &row_ui,
                ChromePaint {
                    origin: egui::pos2(origin.x, y),
                    width,
                    height,
                    chrome: self.chrome,
                    fill: if dragging {
                        tokens.color.brand_subtle
                    } else {
                        tokens.color.bg_elevated
                    },
                    fill_idx,
                    stroke_idx,
                    grip_idx,
                    layer: row_layer,
                },
                &tokens,
            );
            let handle = egui::Rect::from_min_size(
                egui::pos2(origin.x, y),
                vec2(HANDLE_W, (height - ROW_PAD).max(1.0)),
            );
            handle_resps.push(row_ui.interact(
                handle,
                list_id.with("handle").with(i),
                Sense::drag(),
            ));
            if dragging {
                ui.ctx().move_to_top(row_layer);
            }
            painted.push(PaintedRow {
                measure_y: y,
                height,
                fill_idx,
                layer: row_layer,
            });
            y += height;
        }

        let heights: Vec<f32> = painted.iter().map(|row| row.height).collect();
        let total_h = heights.iter().copied().sum::<f32>().max(min_row);
        let list_rect = egui::Rect::from_min_size(origin, vec2(width, total_h));

        if let Some(state) = drag {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                let hover = hover_index(pos.y - list_rect.top(), &heights, n);
                drag = Some(DragState {
                    from: state.from,
                    hover,
                });
            }
        }

        let tops = visual_tops(&heights, drag);
        let mut changed = false;
        for i in 0..n {
            let row_h = heights[i];
            let target_y = list_rect.top() + tops[i];
            let row_spring = list_id.with("row").with(i);
            let final_y = if drag.map(|d| d.from) == Some(i) {
                let y = ui
                    .input(|inp| inp.pointer.interact_pos())
                    .map(|p| {
                        (p.y - row_h / 2.0).clamp(
                            list_rect.top(),
                            (list_rect.bottom() - row_h).max(list_rect.top()),
                        )
                    })
                    .unwrap_or(target_y);
                ui.ctx()
                    .data_mut(|d| d.insert_temp(row_spring, SpringState::at(y)));
                y
            } else {
                spring_f32(ui.ctx(), row_spring, target_y, tokens.motion.spring_layout)
            };
            // Move painting and hit-testing together. Shape translation alone
            // would leave buttons and inputs at the pre-shift measure position.
            let delta = final_y - painted[i].measure_y;
            ui.ctx().set_transform_layer(
                painted[i].layer,
                egui::emath::TSTransform::from_translation(egui::vec2(0.0, delta)),
            );

            let handle_resp = &handle_resps[i];
            if handle_resp.drag_started() {
                drag = Some(DragState { from: i, hover: i });
                changed = true;
            }
            if handle_resp.hovered() || handle_resp.dragged() {
                ui.ctx().set_cursor_icon(if handle_resp.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
            if self.chrome && handle_resp.hovered() && drag.map(|d| d.from) != Some(i) {
                let row = egui::Rect::from_min_size(
                    egui::pos2(list_rect.left(), painted[i].measure_y),
                    vec2(width, (row_h - ROW_PAD).max(1.0)),
                );
                ui.ctx()
                    .layer_painter(painted[i].layer)
                    .with_clip_rect(ui.clip_rect())
                    .set(
                        painted[i].fill_idx,
                        Shape::rect_filled(row, tokens.radius.sm, tokens.color.bg_subtle),
                    );
            }
        }

        if let Some(state) = drag {
            let drop_y = list_rect.top() + heights.iter().take(state.hover).copied().sum::<f32>();
            ui.painter().hline(
                list_rect.x_range(),
                drop_y,
                egui::Stroke::new(2.0_f32, tokens.color.brand),
            );
        }

        let released = ui.input(|i| i.pointer.any_released());
        if released {
            if let Some(state) = drag {
                if state.from != state.hover {
                    array_move(self.items, state.from, state.hover);
                    // Springs are stored by index. Move them with the items so
                    // the next frame keeps each row at its painted position.
                    remap_row_springs(ui.ctx(), list_id, state.from, state.hover, n);
                    changed = true;
                }
            }
            drag = None;
        }

        ui.data_mut(|d| {
            if let Some(state) = drag {
                d.insert_temp(drag_id, state);
            } else {
                d.remove::<DragState>(drag_id);
            }
        });

        let (rect, mut response) = ui.allocate_exact_size(vec2(width, total_h), Sense::hover());
        let _ = rect;
        if changed {
            response.mark_changed();
        }
        response
    }
}

impl<T, F> Widget for SortableList<'_, T, F>
where
    F: FnMut(&mut Ui, SortableRow, &mut T),
{
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}

struct ChromePaint {
    origin: egui::Pos2,
    width: f32,
    height: f32,
    chrome: bool,
    fill: egui::Color32,
    fill_idx: egui::layers::ShapeIdx,
    stroke_idx: egui::layers::ShapeIdx,
    grip_idx: [egui::layers::ShapeIdx; 3],
    layer: egui::LayerId,
}

fn set_row_chrome(ui: &Ui, chrome: ChromePaint, tokens: &crate::foundation::tokens::Tokens) {
    let painter = ui
        .ctx()
        .layer_painter(chrome.layer)
        .with_clip_rect(ui.clip_rect());
    let row = egui::Rect::from_min_size(
        chrome.origin,
        vec2(chrome.width, (chrome.height - ROW_PAD).max(1.0)),
    );
    if chrome.chrome {
        painter.set(
            chrome.fill_idx,
            Shape::rect_filled(row, tokens.radius.sm, chrome.fill),
        );
        painter.set(
            chrome.stroke_idx,
            Shape::rect_stroke(
                row,
                tokens.radius.sm,
                egui::Stroke::new(1.0_f32, tokens.color.border),
                egui::StrokeKind::Inside,
            ),
        );
    }
    for (g, idx) in chrome.grip_idx.iter().enumerate() {
        let gy = row.center().y - 5.0 + g as f32 * 5.0;
        painter.set(
            *idx,
            Shape::hline(
                (row.left() + 10.0)..=(row.left() + 18.0),
                gy,
                egui::Stroke::new(1.2_f32, tokens.color.fg_muted),
            ),
        );
    }
}

struct ContentPaint<'a, T, F> {
    origin: egui::Pos2,
    width: f32,
    index: usize,
    dragging: bool,
    item: &'a mut T,
    render: &'a mut F,
    min_row: f32,
    layer: egui::LayerId,
}

fn paint_sort_content<T, F>(ui: &mut Ui, content: ContentPaint<'_, T, F>) -> f32
where
    F: FnMut(&mut Ui, SortableRow, &mut T),
{
    let content_width = (content.width - HANDLE_W - 12.0).max(24.0);
    let rect = egui::Rect::from_min_size(
        egui::pos2(content.origin.x + HANDLE_W + 4.0, content.origin.y + 2.0),
        vec2(content_width, 4096.0),
    );
    // `new_child` does not advance the parent cursor, so the list can
    // allocate the measured height after every row has been laid out.
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .layer_id(content.layer)
            .sense(egui::Sense::hover())
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_max_width(content_width);
    (content.render)(
        &mut child,
        SortableRow {
            index: content.index,
            dragging: content.dragging,
        },
        content.item,
    );
    (child.min_rect().height() + 4.0 + ROW_PAD).max(content.min_row)
}

fn remap_row_springs(ctx: &egui::Context, list_id: egui::Id, from: usize, to: usize, n: usize) {
    let mut states: Vec<Option<SpringState>> = (0..n)
        .map(|i| ctx.data(|d| d.get_temp::<SpringState>(list_id.with("row").with(i))))
        .collect();
    array_move(&mut states, from, to);
    for (i, state) in states.into_iter().enumerate() {
        let id = list_id.with("row").with(i);
        ctx.data_mut(|d| {
            if let Some(state) = state {
                d.insert_temp(id, state);
            } else {
                d.remove::<SpringState>(id);
            }
        });
    }
}

fn hover_index(rel_y: f32, heights: &[f32], n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let mut acc = 0.0;
    for (i, height) in heights.iter().enumerate() {
        acc += *height;
        if rel_y < acc {
            return i;
        }
    }
    n.saturating_sub(1)
}

fn visual_tops(heights: &[f32], drag: Option<DragState>) -> Vec<f32> {
    let n = heights.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| visual_index(i, drag));
    let mut tops = vec![0.0; n];
    let mut y = 0.0;
    for i in order {
        tops[i] = y;
        y += heights[i];
    }
    tops
}

fn visual_index(i: usize, drag: Option<DragState>) -> usize {
    let Some(drag) = drag else {
        return i;
    };
    if i == drag.from {
        return drag.hover;
    }
    if drag.from < drag.hover && i > drag.from && i <= drag.hover {
        i - 1
    } else if drag.from > drag.hover && i < drag.from && i >= drag.hover {
        i + 1
    } else {
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbors_shift_toward_the_gap() {
        let down = Some(DragState { from: 0, hover: 2 });
        assert_eq!(visual_index(0, down), 2);
        assert_eq!(visual_index(1, down), 0);
        assert_eq!(visual_index(2, down), 1);
        assert_eq!(visual_index(3, down), 3);

        let up = Some(DragState { from: 3, hover: 1 });
        assert_eq!(visual_index(0, up), 0);
        assert_eq!(visual_index(1, up), 2);
        assert_eq!(visual_index(2, up), 3);
        assert_eq!(visual_index(3, up), 1);
    }
}

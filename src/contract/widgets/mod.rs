mod alert;
mod badge;
mod button;
mod card;
mod checkbox;
mod choice;
mod copy_button;
mod divider;
mod glass;
mod input;
mod kbd;
mod number_flow;
mod overlay;
mod progress;
mod radio;
mod select;
mod sortable;
mod switch;
mod tabs;
mod tag;
mod textarea;

pub use alert::Alert;
pub use badge::Badge;
pub use button::Button;
pub use card::Card;
pub use checkbox::Checkbox;
pub use choice::Choice;
pub use copy_button::CopyButton;
pub use divider::Divider;
pub use glass::GlassPanel;
pub use input::Input;
pub use kbd::Kbd;
pub use number_flow::{array_move, NumberFlow};
pub use overlay::{Popover, Tooltip};
pub use progress::Progress;
pub use radio::{Radio, RadioGroup};
pub use select::Select;
pub use sortable::{SortableList, SortableRow};
pub use switch::Switch;
pub use tabs::{Segmented, Tabs};
pub use tag::Tag;
pub use textarea::TextArea;

use egui::{Response, Ui};

use crate::foundation::focus::focus_visible;
use crate::foundation::motion::painted_tokens;
use crate::foundation::theme::current_slots;

/// Widget rect in screen coordinates, including any sortable-row layer shift.
pub(crate) fn anchor_rect(response: &Response) -> egui::Rect {
    response
        .ctx
        .layer_transform_to_global(response.layer_id)
        .map(|to_global| to_global * response.rect)
        .unwrap_or(response.rect)
}

pub(crate) fn paint_widget_focus(ui: &Ui, response: &Response, radius: f32) {
    let tokens = painted_tokens(ui.ctx());
    let visible = focus_visible(ui.ctx(), response.has_focus());
    crate::foundation::focus::paint_focus_ring(
        ui.painter(),
        response.rect,
        radius,
        &tokens,
        visible,
    );
}

pub(crate) fn slots(ui: &Ui) -> std::sync::Arc<dyn crate::contract::slots::StyleSlots> {
    current_slots(ui.ctx())
}

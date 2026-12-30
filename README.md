# egui-skin

English | [简体中文](README_cn.md)

Pure-Rust design system and UI component library for [`egui`](https://github.com/emilk/egui), modeled after [QSkin](https://github.com/jnchen/QSkin).

One style contract, four design languages (TDesign, Ant Design, Arco Design, shadcn), light and dark — eight themes, hot-switchable at runtime. No WebView, no Electron, no web runtime.

MIT OR Apache-2.0.

## Why

QSkin exists so the same business UI can ship as TDesign for one customer and shadcn for another, on native desktops including older machines and domestic Linux (Kylin, UOS, openEuler, LoongArch) as well as Windows and macOS. `egui-skin` carries that architecture onto `egui` / `eframe`:

1. **Foundation** — tokens, focus ring, typography, CJK font loading. UI-agnostic.
2. **Style contract** — controls own state, keyboard focus, and layout. Backgrounds, indicators, and overlays go through replaceable slots.
3. **Themes** — each language is tokens plus slot mappings. Switching themes never changes widget or app code.

## Quick start

The library builds on Rust 1.85. `cargo test --all-targets` uses the committed lockfile, which pins the example and image dev-dependencies to versions that also build on 1.85.

```toml
[dependencies]
egui-skin = "0.1"
egui = "0.32"
```

```rust
egui_skin::install_cjk_fonts(ctx);
egui_skin::apply_theme(ctx, egui_skin::ThemeId::TDesign, egui_skin::Mode::Light);

ui.add(egui_skin::Button::primary("保存"));
```

Leaf widgets implement `egui::Widget`, so call them with `ui.add(...)`. `Card` and `GlassPanel` wrap children. `Tooltip` and `Popover` stay anchored to an existing `Response`. Keyboard focus rings are tracked inside the library; hosts do not call a per-frame hook.

Gallery:

```bash
cargo run --example gallery
```

The gallery UI is Chinese by default, with an English toggle. Use the top bar to switch among the four languages and light/dark.

## Widgets

```rust
ui.add(egui_skin::Button::primary("Save"));
ui.add(egui_skin::Checkbox::new(&mut accepted, "Accept terms"));
ui.add(egui_skin::Radio::new(&mut plan, Plan::Pro, "Pro"));
ui.add(egui_skin::RadioGroup::new(
    &mut plan,
    [(Plan::Free, "Free"), (Plan::Pro, "Pro")],
));
ui.add(egui_skin::Switch::new(&mut notify, "Notifications"));
ui.add(egui_skin::CopyButton::new("INV-2048"));

ui.add(
    egui_skin::Input::new(&mut name)
        .placeholder("Name")
        .clearable(true),
);
ui.add(egui_skin::TextArea::new(&mut notes).rows(4));
ui.add(egui_skin::Select::new(
    &mut city,
    [("beijing", "Beijing"), ("shanghai", "Shanghai")],
));
ui.add(egui_skin::Tabs::new(
    &mut tab,
    [("overview", "Overview"), ("details", "Details")],
));
ui.add(egui_skin::Segmented::new(
    &mut range,
    [("day", "Day"), ("week", "Week"), ("month", "Month")],
));

ui.add(egui_skin::Badge::new("3").intent(egui_skin::Intent::Danger));
ui.add(egui_skin::Tag::new("Beta").intent(egui_skin::Intent::Info));
ui.add(egui_skin::Kbd::new("Ctrl+K"));
ui.add(egui_skin::Divider::horizontal());
ui.add(egui_skin::Alert::new("Saved", "The invoice is stored.").intent(egui_skin::Intent::Success));
ui.add(egui_skin::Progress::new(0.62).width(280.0));
ui.add(egui_skin::NumberFlow::new(1280.0).prefix("$"));

ui.add(egui_skin::SortableList::new(&mut orders, |ui, row, order| {
    ui.label(format!("{}. {}", row.index + 1, order.title));
    ui.add(egui_skin::Input::new(&mut order.note));
    ui.add(egui_skin::Button::new("Open"));
}));

egui_skin::Card::show(ui, |ui| {
    ui.label("Card body");
});
egui_skin::GlassPanel::show(ui, |ui| {
    ui.label("Translucent panel");
});

let tip = ui.add(egui_skin::Button::new("Hover me"));
egui_skin::Tooltip::show(&tip, "More detail");

let anchor = ui.add(egui_skin::Button::primary("Open"));
if anchor.clicked() {
    popover_open = !popover_open;
}
egui_skin::Popover::new(&mut popover_open, "Details", "Press Esc to close.").show(ui, &anchor);
```

`Select`, `Tabs`, `Segmented`, and `RadioGroup` bind the selected value (`&mut T` where `T: PartialEq + Clone`). Options are values (`T: Display`) or `(value, label)` pairs. A single `Radio` writes its value into the bound state and stays selected when clicked again.

`SortableList` is generic. The row renderer receives the row index and `&mut T`, so a row can show its position, edit the item, and host action buttons. Drag starts from the handle, row height follows the rendered content, and the list uses the available width. Drag reorder, neighbor movement, and the drop indicator stay in the library. Call `.chrome(false)` when the row paints its own surface.

## Custom drawing and restyling

Application-drawn controls should paint on top of egui-skin. Use [`style`](src/style.rs) for the active tokens, style slots, field-state resolution, and paint helpers. Built-in widgets read the installed slots, so a host can restyle them without forking the library.

Public customization surface:

- Tokens: `current_tokens`, `painted_tokens`, `install_tokens`, `update_tokens`, and the `Tokens` structs
- Slots: `StyleSlots`, `current_slots`, `install_slots`, `install_slot_override`, `SlotOverride`, `clear_style_overrides`, `field_paint`, `button_paint`, `paint_button`, `paint_field`, `paint_checkbox`, `paint_radio`, `paint_switch`, `paint_tab_indicator`, `paint_overlay`, `FieldVisual`, `ButtonVisual`, `ToggleVisual`, `FieldPaint`, `ButtonPaint`
- Field state: `resolve_field_state` with priority **error > focus > hover > normal**
- Paint helpers: `paint_field`, `paint_rounded`, `paint_halo`, `paint_focus_ring`, `paint_check_mark`, `paint_chevron`, `intent_colors`, `focus_visible`

`SlotOverride` is a builder of optional closures. Each closure receives the current slot implementation, so a partial override can reuse the previous decision. Unspecified decisions stay as they are. Distinct decisions compose. Installing the same decisions again replaces those closures and does not nest another wrapper, so a host can call `install_slot_override` every frame from `update`. Calling `install_tokens` with the same tokens is a no-op and does not restart a transition. Calling `apply_theme` every frame with the same language and mode leaves an installed override in place. A real language or mode change restores that theme's tokens and slots.

```rust
use egui_skin::style::{install_slot_override, install_tokens, SlotOverride};

install_slot_override(
    ctx,
    SlotOverride::new().button_paint(|base, tokens, visual| {
        let mut paint = base.button_paint(tokens, visual);
        paint.fill = tokens.color.success;
        paint
    }),
);

let mut tokens = egui_skin::current_tokens(ctx);
tokens.radius.md = 10.0;
install_tokens(ctx, tokens);

install_slot_override(
    ctx,
    SlotOverride::new().paint_button(|base, ui, chrome| {
        base.paint_button(ui, chrome);
        ui.painter().circle_filled(
            chrome.paint_rect.right_center(),
            3.0,
            chrome.tokens.color.brand,
        );
    }),
);
```

Example: paint a custom field chrome into a caller-chosen rectangle.

```rust
use egui_skin::style::{
    current_slots, focus_visible, paint_field, paint_focus_ring, painted_tokens,
    resolve_field_state, FieldVisual,
};

let tokens = painted_tokens(ui.ctx());
let slots = current_slots(ui.ctx());
let rect = egui::Rect::from_min_size(egui::pos2(24.0, 40.0), egui::vec2(220.0, tokens.size.control_md));
let hovered = ui.rect_contains_pointer(rect);
let focused = false;
let error = false;
let _state = resolve_field_state(error, true, focused, hovered);
let paint = slots.field_paint(
    &tokens,
    FieldVisual {
        hovered,
        focused,
        enabled: true,
        error,
    },
);
paint_field(ui.painter(), rect, tokens.radius.md, &paint);
paint_focus_ring(
    ui.painter(),
    rect,
    tokens.radius.md,
    &tokens,
    focus_visible(ui.ctx(), focused),
);
```

A custom tag or chip uses the same tokens: `intent_colors(&tokens, Intent::Success)` plus `paint_rounded` at whatever rectangle the application chooses.

Theme switching stays on the crate root and in [`theme`](src/theme.rs): `apply_theme`, `set_mode`, `toggle_mode`, `ThemeId`, `Mode`, and `all_themes`.

## Architecture

```
┌─────────────────────────────────────────────┐
│  Themes                                     │
│  TDesign · Ant Design · Arco Design · shadcn│
│  tokens + slot mappings, no control logic   │
├─────────────────────────────────────────────┤
│  Style contract                             │
│  Button Input Checkbox Radio Switch Select  │
│  Tabs Segmented Badge Tag Kbd Divider Card  │
│  Alert Progress Tooltip Popover             │
│  NumberFlow CopyButton SortableList Glass   │
├─────────────────────────────────────────────┤
│  Foundation                                 │
│  Tokens · FocusRing · Type · CJK fonts      │
│  Cubic bezier · springs · reduced motion    │
└─────────────────────────────────────────────┘
```

Visual rules carried over from QSkin:

- Field state priority: **error > focus > hover > normal**
- Arco (and the sunken-input rule): idle inputs sit darker than the page and brighten on focus
- Focus ring instead of heavy drop shadows; ring follows `:focus-visible` (keyboard only)
- Short color transitions (`motion.fast` = 120 ms)
- Motion lives in foundation tokens: each theme supplies a cubic-bezier curve, durations, and spring coefficients. Widget call sites stay the same when a theme changes timing.
- egui 0.32 has no OS reduced-motion preference. Call `set_reduced_motion(ctx, true)` (the gallery exposes a switch) to snap nonessential animation.
- Theme and mode switches cross-fade colors. `current_tokens` stays the exact target; widgets paint with `painted_tokens`.
- Liquid glass is approximated with a translucent fill and a hairline rim. egui cannot refract or blur the framebuffer behind a widget.

Theme signatures:

| Language | Radius (md) | Control scale | Default button | Input idle |
|---|---|---|---|---|
| TDesign | 3 | 24 / 32 / 40 | outline, hover recolors border | elevated + border |
| Ant Design | 6 | 24 / 32 / 40 | outline, hover uses brandHover | elevated + border |
| Arco Design | 4 | 28 / 32 / 36 | gray filled secondary | gray sunken, white on focus |
| shadcn | 6 | 32 / 36 / 40 | near-black solid, medium weight | outline + offset ring |

## Tests

```bash
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

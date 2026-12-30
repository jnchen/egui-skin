# egui-skin

[English](README.md) | 简体中文

面向 [`egui`](https://github.com/emilk/egui) 的纯 Rust 设计系统与 UI 组件库，架构参照 [QSkin](https://github.com/jnchen/QSkin)。

一套样式契约，四种设计语言（TDesign、Ant Design、Arco Design、shadcn），浅色与深色，共八套主题，可在运行时热切换。没有 WebView，没有 Electron，也没有 Web 运行时。

MIT OR Apache-2.0。

## 为什么做这个

QSkin 的目标是让同一套业务界面，对一个客户交付 TDesign，对另一个客户交付 shadcn，并且跑在原生桌面上，包括较旧的机器和国产 Linux（麒麟、统信 UOS、openEuler、龙芯），以及 Windows 和 macOS。`egui-skin` 把这套架构带到 `egui` / `eframe` 上：

1. **基础层** — 令牌、焦点环、字体排印、中日韩字体加载。与具体 UI 无关。
2. **样式契约** — 控件自己管理状态、键盘焦点和布局。背景、指示器和浮层通过可替换的插槽绘制。
3. **主题** — 每种语言是一组令牌加上插槽映射。切换主题不会改控件代码或应用代码。

## 快速开始

库可以在 Rust 1.85 上构建。`cargo test --all-targets` 使用已提交的 lockfile，其中示例和 image 开发依赖被固定在同样能在 1.85 上构建的版本。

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

叶子控件实现了 `egui::Widget`，因此用 `ui.add(...)` 调用。`Card` 和 `GlassPanel` 包裹子内容。`Tooltip` 和 `Popover` 锚定在已有的 `Response` 上。键盘焦点环由库内部跟踪；宿主不需要调用逐帧钩子。

示例库：

```bash
cargo run --example gallery
```

示例库界面默认是中文，并提供英文切换。用顶栏在四种语言以及浅色/深色之间切换。

## 控件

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

`Select`、`Tabs`、`Segmented` 和 `RadioGroup` 绑定选中的值（`&mut T`，其中 `T: PartialEq + Clone`）。选项可以是值（`T: Display`），也可以是 `(value, label)` 对。单独的 `Radio` 会把自身的值写入绑定状态，再次点击时保持选中。

`SortableList` 是泛型的。行渲染器会收到行下标和 `&mut T`，因此一行可以显示位置、编辑该项，并放置操作按钮。拖动从手柄开始，行高跟随渲染出的内容，列表使用可用宽度。拖动重排、相邻行移动和放置指示线都留在库内。当行自己绘制表面时，调用 `.chrome(false)`。

## 自定义绘制与换肤

应用自己绘制的控件应当画在 egui-skin 之上。用 [`style`](src/style.rs) 读取当前令牌、样式插槽、字段状态判定和绘制辅助函数。内置控件读取已安装的插槽，因此宿主可以在不分叉库的情况下换肤。

公开的定制接口：

- 令牌：`current_tokens`、`painted_tokens`、`install_tokens`、`update_tokens`，以及 `Tokens` 结构体
- 插槽：`StyleSlots`、`current_slots`、`install_slots`、`install_slot_override`、`SlotOverride`、`clear_style_overrides`、`field_paint`、`button_paint`、`paint_button`、`paint_field`、`paint_checkbox`、`paint_radio`、`paint_switch`、`paint_tab_indicator`、`paint_overlay`、`FieldVisual`、`ButtonVisual`、`ToggleVisual`、`FieldPaint`、`ButtonPaint`
- 字段状态：`resolve_field_state`，优先级为 **error > focus > hover > normal**
- 绘制辅助：`paint_field`、`paint_rounded`、`paint_halo`、`paint_focus_ring`、`paint_check_mark`、`paint_chevron`、`intent_colors`、`focus_visible`

`SlotOverride` 是由可选闭包组成的构建器。每个闭包都会收到当前的插槽实现，因此局部覆盖可以复用先前的判定。未指定的判定保持原样。不同的判定可以组合。再次安装相同的判定会替换这些闭包，而不会再套一层包装，因此宿主可以在 `update` 里每帧调用 `install_slot_override`。用相同令牌调用 `install_tokens` 是空操作，不会重新开始过渡。每帧用相同的语言和模式调用 `apply_theme`，会保留已安装的覆盖。真正的语言或模式变化会恢复该主题的令牌和插槽。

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

示例：把自定义字段外观画进调用方指定的矩形。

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

自定义标签或芯片使用同一套令牌：`intent_colors(&tokens, Intent::Success)`，再加上 `paint_rounded`，矩形由应用自行决定。

主题切换留在 crate 根和 [`theme`](src/theme.rs) 中：`apply_theme`、`set_mode`、`toggle_mode`、`ThemeId`、`Mode` 和 `all_themes`。

## 架构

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

从 QSkin 延续下来的视觉规则：

- 字段状态优先级：**error > focus > hover > normal**
- Arco（以及下沉输入规则）：未聚焦的输入框比页面更深，聚焦后变亮
- 用焦点环代替厚重的投影；焦点环跟随 `:focus-visible`（仅键盘）
- 短颜色过渡（`motion.fast` = 120 ms）
- 动效写在基础层令牌里：每套主题提供一条三次贝塞尔曲线、时长和弹簧系数。主题改变节奏时，控件调用点保持不变。
- egui 0.32 没有操作系统的减少动态效果偏好。调用 `set_reduced_motion(ctx, true)`（示例库提供了开关）可以让非必要动画直接到位。
- 主题和模式切换会对颜色做交叉淡化。`current_tokens` 保持精确的目标值；控件用 `painted_tokens` 绘制。
- 液态玻璃用半透明填充和细描边近似。egui 无法折射或模糊控件背后的帧缓冲。

主题特征：

| 语言 | 圆角 (md) | 控件尺寸 | 默认按钮 | 输入框静止态 |
|---|---|---|---|---|
| TDesign | 3 | 24 / 32 / 40 | 描边，悬停时边框改色 | 抬升 + 边框 |
| Ant Design | 6 | 24 / 32 / 40 | 描边，悬停使用 brandHover | 抬升 + 边框 |
| Arco Design | 4 | 28 / 32 / 36 | 灰色填充的次要按钮 | 灰色下沉，聚焦后变白 |
| shadcn | 6 | 32 / 36 / 40 | 近黑实心，中等字重 | 描边 + 外偏焦点环 |

## 测试

```bash
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

## 许可证

可任选其一：

- Apache License, Version 2.0（[LICENSE-APACHE](LICENSE-APACHE)）
- MIT license（[LICENSE-MIT](LICENSE-MIT)）

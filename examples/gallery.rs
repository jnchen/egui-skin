//! Native desktop gallery for egui-skin.
//!
//! ```text
//! cargo run --example gallery
//! cargo run --example gallery -- --theme shadcn --mode light --screenshot /tmp/shot.png
//! ```

use std::path::PathBuf;

use eframe::egui::{self, ColorImage, ViewportCommand};
use egui_skin::{
    apply_theme, install_cjk_fonts, painted_tokens, set_reduced_motion, Alert, Badge, Button, Card,
    Checkbox, ControlSize, CopyButton, Divider, GlassPanel, Input, Intent, Kbd, Mode, NumberFlow,
    Popover, Progress, Radio, RadioGroup, Segmented, Select, SortableList, Switch, Tabs, Tag,
    TextArea, ThemeId, Tooltip,
};

struct OrderRow {
    id: &'static str,
    title_zh: &'static str,
    title_en: &'static str,
    note: String,
}

fn main() -> eframe::Result<()> {
    let args = Args::parse();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 980.0])
            .with_title("egui-skin gallery"),
        ..Default::default()
    };
    eframe::run_native(
        "egui-skin gallery",
        options,
        Box::new(move |cc| {
            install_cjk_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, args.theme, args.mode);
            Ok(Box::new(Gallery::new(args)))
        }),
    )
}

struct Args {
    theme: ThemeId,
    mode: Mode,
    lang_zh: bool,
    screenshot: Option<PathBuf>,
    exit_after: u32,
    scroll_end: bool,
}

impl Args {
    fn parse() -> Self {
        let mut theme = ThemeId::TDesign;
        let mut mode = Mode::Light;
        let mut lang_zh = true;
        let mut screenshot = None;
        let mut exit_after = 24;
        let mut scroll_end = false;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--theme" => {
                    if let Some(v) = args.next() {
                        if let Some(id) = ThemeId::parse(&v) {
                            theme = id;
                        }
                    }
                }
                "--mode" => {
                    if let Some(v) = args.next() {
                        if let Some(m) = Mode::parse(&v) {
                            mode = m;
                        }
                    }
                }
                "--lang" => {
                    if let Some(v) = args.next() {
                        lang_zh = v != "en";
                    }
                }
                "--screenshot" => {
                    screenshot = args.next().map(PathBuf::from);
                }
                "--exit-after" => {
                    if let Some(v) = args.next() {
                        exit_after = v.parse().unwrap_or(24);
                    }
                }
                "--scroll-end" => {
                    scroll_end = true;
                }
                _ => {}
            }
        }
        Self {
            theme,
            mode,
            lang_zh,
            screenshot,
            exit_after,
            scroll_end,
        }
    }
}

struct Gallery {
    theme: ThemeId,
    mode: Mode,
    zh: bool,
    name: String,
    email: String,
    notes: String,
    error_value: String,
    disabled_value: String,
    checked: bool,
    mixed: bool,
    radio: &'static str,
    plan: &'static str,
    notify: bool,
    select: &'static str,
    tab: &'static str,
    seg: &'static str,
    progress: f32,
    popover: bool,
    clicks: u32,
    reduced: bool,
    metric: f64,
    orders: Vec<OrderRow>,
    submit_until: f64,
    submit_done_until: f64,
    ease_on: bool,
    screenshot: Option<PathBuf>,
    frames: u32,
    exit_after: u32,
    shot_requested: bool,
    scroll_end: bool,
}

impl Gallery {
    fn new(args: Args) -> Self {
        Self {
            theme: args.theme,
            mode: args.mode,
            zh: args.lang_zh,
            name: "示例".into(),
            email: "dev@example.com".into(),
            notes: String::new(),
            error_value: "bad@".into(),
            disabled_value: "readonly".into(),
            checked: true,
            mixed: false,
            radio: "alpha",
            plan: "team",
            notify: true,
            select: "beijing",
            tab: "overview",
            seg: "day",
            progress: 0.62,
            popover: false,
            clicks: 0,
            reduced: false,
            metric: 1280.0,
            orders: vec![
                OrderRow {
                    id: "A",
                    title_zh: "订单 A",
                    title_en: "Order A",
                    note: String::new(),
                },
                OrderRow {
                    id: "B",
                    title_zh: "订单 B",
                    title_en: "Order B",
                    note: String::new(),
                },
                OrderRow {
                    id: "C",
                    title_zh: "订单 C",
                    title_en: "Order C",
                    note: String::new(),
                },
                OrderRow {
                    id: "D",
                    title_zh: "订单 D",
                    title_en: "Order D",
                    note: String::new(),
                },
            ],
            submit_until: 0.0,
            submit_done_until: 0.0,
            ease_on: false,
            screenshot: args.screenshot,
            frames: 0,
            exit_after: args.exit_after,
            shot_requested: false,
            scroll_end: args.scroll_end,
        }
    }

    fn t<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.zh {
            zh
        } else {
            en
        }
    }
}

impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_theme(ctx, self.theme, self.mode);
        set_reduced_motion(ctx, self.reduced);
        self.frames += 1;

        let tokens = painted_tokens(ctx);
        let now = ctx.input(|i| i.time);
        let submitting = now < self.submit_until;
        let submitted = !submitting && now < self.submit_done_until;

        egui::TopBottomPanel::top("top")
            .frame(
                egui::Frame::NONE
                    .fill(tokens.color.bg_elevated)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("egui-skin")
                            .size(tokens.font.lg)
                            .color(tokens.color.fg)
                            .strong(),
                    );
                    ui.label(
                        egui::RichText::new(self.t("组件画廊", "Component gallery"))
                            .size(tokens.font.sm)
                            .color(tokens.color.fg_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(Button::ghost(self.t("English", "中文")).size(ControlSize::Sm))
                            .clicked()
                        {
                            self.zh = !self.zh;
                        }
                        if ui
                            .add(
                                Button::ghost(if self.mode == Mode::Light {
                                    self.t("深色", "Dark")
                                } else {
                                    self.t("浅色", "Light")
                                })
                                .size(ControlSize::Sm),
                            )
                            .clicked()
                        {
                            self.mode = self.mode.toggle();
                        }
                        for id in ThemeId::ALL.iter().rev() {
                            let selected = *id == self.theme;
                            let btn = if selected {
                                Button::primary(id.as_str()).size(ControlSize::Sm)
                            } else {
                                Button::ghost(id.as_str()).size(ControlSize::Sm)
                            };
                            if ui.add(btn).clicked() {
                                self.theme = *id;
                            }
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(tokens.color.bg).inner_margin(20.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(tokens.space.sm, tokens.space.md);

                    egui_skin::heading_enter(ui, self.t("动效", "Motion"), 3);
                    ui.horizontal_wrapped(|ui| {
                        let reduced_label = self.t("减少动效", "Reduce motion").to_string();
                        ui.add(Switch::new(&mut self.reduced, reduced_label));
                        if ui
                            .add(Button::new(self.t("播放缓动", "Play easing")))
                            .clicked()
                        {
                            self.ease_on = !self.ease_on;
                        }
                        if ui
                            .add(Button::primary(self.t("数值 +37", "Value +37")))
                            .clicked()
                        {
                            self.metric += 37.0;
                        }
                        if ui.add(Button::new(self.t("数值 −19", "Value −19"))).clicked() {
                            self.metric -= 19.0;
                        }
                        let submit_label = if submitting {
                            self.t("提交中", "Submitting")
                        } else if submitted {
                            self.t("已完成", "Done")
                        } else {
                            self.t("提交", "Submit")
                        };
                        if ui
                            .add(
                                Button::primary(submit_label)
                                    .loading(submitting)
                                    .done(submitted)
                                    .min_width(96.0),
                            )
                            .clicked()
                            && !submitting
                        {
                            self.submit_until = now + 1.1;
                            self.submit_done_until = now + 2.6;
                        }
                        ui.add(
                            CopyButton::new("egui-skin")
                                .labels(self.t("复制", "Copy"), self.t("已复制", "Copied")),
                        );
                    });

                    ui.horizontal(|ui| {
                        egui_skin::body(ui, self.t("滚动数字", "Rolling number"));
                        ui.add(NumberFlow::new(self.metric));
                    });

                    paint_motion_tracks(ui, self.ease_on, self.t("缓动位移", "Eased travel"), self.t("弹簧位移", "Spring travel"));

                    egui_skin::caption(
                        ui,
                        self.t(
                            "拖动下列条目可重排，邻近项会让位。",
                            "Drag rows to reorder; neighbors move aside.",
                        ),
                    );
                    let zh = self.zh;
                    ui.add(SortableList::new(&mut self.orders, |ui, row, item| {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "{}. {}  {}",
                                row.index + 1,
                                item.id,
                                if zh { item.title_zh } else { item.title_en }
                            ));
                            ui.add(Input::new(&mut item.note).desired_width(140.0));
                        });
                    }));

                    paint_glass_sample(
                        ui,
                        self.t(
                            "半透明表面与细描边。egui 无法折射背后的内容。",
                            "Translucent surface with a hairline rim. egui cannot refract the backdrop.",
                        ),
                    );

                    ui.add(Divider::horizontal());
                    egui_skin::heading_enter(ui, self.t("按钮", "Buttons"), 3);
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(Button::primary(self.t("主要", "Primary"))).clicked() {
                            self.clicks += 1;
                        }
                        ui.add(Button::new(self.t("默认", "Default")));
                        ui.add(Button::ghost(self.t("幽灵", "Ghost")));
                        ui.add(Button::text_variant(self.t("文字", "Text")));
                        ui.add(Button::danger(self.t("危险", "Danger")));
                        ui.add(Button::primary(self.t("小号", "Small")).size(ControlSize::Sm));
                        ui.add(Button::primary(self.t("大号", "Large")).size(ControlSize::Lg));
                        ui.add(Button::primary(self.t("加载中", "Loading")).loading(true));
                        ui.add(Button::new(self.t("禁用", "Disabled")).enabled(false));
                    });
                    egui_skin::caption(
                        ui,
                        format!("{} {}", self.t("点击次数", "Clicks"), self.clicks),
                    );

                    ui.add(Divider::horizontal());
                    egui_skin::heading(ui, self.t("输入", "Inputs"), 3);
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            egui_skin::caption(ui, self.t("默认可清空", "Clearable"));
                            let placeholder = self.t("请输入名称", "Enter a name").to_string();
                            ui.add(
                                Input::new(&mut self.name)
                                    .placeholder(placeholder)
                                    .clearable(true)
                                    .desired_width(240.0),
                            );
                        });
                        ui.vertical(|ui| {
                            egui_skin::caption(ui, self.t("前缀 / 后缀", "Prefix / suffix"));
                            ui.add(
                                Input::new(&mut self.email)
                                    .prefix("@")
                                    .suffix(".com")
                                    .desired_width(280.0),
                            );
                        });
                        ui.vertical(|ui| {
                            egui_skin::caption(ui, self.t("错误态", "Error"));
                            ui.add(
                                Input::new(&mut self.error_value)
                                    .error(true)
                                    .desired_width(240.0),
                            );
                        });
                        ui.vertical(|ui| {
                            egui_skin::caption(ui, self.t("禁用", "Disabled"));
                            ui.add(
                                Input::new(&mut self.disabled_value)
                                    .enabled(false)
                                    .desired_width(240.0),
                            );
                        });
                    });
                    let notes_ph = self.t("多行文本…", "Multiline text…").to_string();
                    ui.add(
                        TextArea::new(&mut self.notes)
                            .placeholder(notes_ph)
                            .desired_width(520.0),
                    );

                    ui.add(Divider::horizontal());
                    egui_skin::heading(ui, self.t("选择", "Selection"), 3);
                    let accept = self.t("同意协议", "Accept terms").to_string();
                    let mixed = self.t("半选", "Indeterminate").to_string();
                    let disabled = self.t("禁用", "Disabled").to_string();
                    ui.horizontal_wrapped(|ui| {
                        ui.add(Checkbox::new(&mut self.checked, accept));
                        ui.add(Checkbox::new(&mut self.mixed, mixed).indeterminate(true));
                        ui.add(Checkbox::new(&mut self.checked, disabled).enabled(false));
                    });
                    let plan_label = self.t("团队方案", "Team plan");
                    ui.add(Radio::new(&mut self.plan, "team", plan_label));
                    let radio_options = [
                        ("alpha", self.t("选项甲", "Alpha")),
                        ("beta", self.t("选项乙", "Beta")),
                        ("gamma", self.t("选项丙", "Gamma")),
                    ];
                    ui.add(RadioGroup::new(&mut self.radio, radio_options));
                    let notify_label = self.t("启用通知", "Enable notifications").to_string();
                    ui.add(Switch::new(&mut self.notify, notify_label));
                    ui.horizontal(|ui| {
                        egui_skin::body(ui, self.t("城市", "City"));
                        let cities = [
                            ("beijing", self.t("北京", "Beijing")),
                            ("shanghai", self.t("上海", "Shanghai")),
                            ("shenzhen", self.t("深圳", "Shenzhen")),
                            ("hangzhou", self.t("杭州", "Hangzhou")),
                        ];
                        ui.add(Select::new(&mut self.select, cities).width(200.0));
                    });

                    ui.add(Divider::horizontal());
                    egui_skin::heading(ui, self.t("导航", "Navigation"), 3);
                    let tabs = [
                        ("overview", self.t("概览", "Overview")),
                        ("details", self.t("明细", "Details")),
                        ("settings", self.t("设置", "Settings")),
                    ];
                    ui.add(Tabs::new(&mut self.tab, tabs));
                    let segments = [
                        ("day", self.t("日", "Day")),
                        ("week", self.t("周", "Week")),
                        ("month", self.t("月", "Month")),
                    ];
                    ui.add(Segmented::new(&mut self.seg, segments));

                    ui.add(Divider::horizontal());
                    egui_skin::heading(ui, self.t("展示", "Display"), 3);
                    ui.horizontal_wrapped(|ui| {
                        ui.add(Badge::new("3").intent(Intent::Danger));
                        ui.add(Badge::new("12").intent(Intent::Info));
                        ui.add(Tag::new(self.t("默认", "Default")));
                        ui.add(Tag::new(self.t("成功", "Success")).intent(Intent::Success));
                        ui.add(Tag::new(self.t("警告", "Warning")).intent(Intent::Warning));
                        ui.add(Tag::new(self.t("危险", "Danger")).intent(Intent::Danger));
                        ui.add(Kbd::new("Ctrl"));
                        ui.add(Kbd::new("K"));
                    });

                    Card::show(ui, |ui| {
                        egui_skin::heading(ui, self.t("卡片", "Card"), 3);
                        egui_skin::body(
                            ui,
                            self.t(
                                "卡片使用抬升底与细描边，不靠厚重投影。",
                                "Cards use an elevated fill and a hairline border.",
                            ),
                        );
                    });

                    ui.add(
                        Alert::new(
                            self.t("信息", "Info"),
                            self.t("这是一条信息提示。", "This is an informational alert."),
                        )
                        .intent(Intent::Info),
                    );
                    ui.add(
                        Alert::new(
                            self.t("成功", "Success"),
                            self.t("保存完成。", "Saved successfully."),
                        )
                        .intent(Intent::Success),
                    );
                    ui.add(
                        Alert::new(
                            self.t("警告", "Warning"),
                            self.t("请检查输入。", "Please review the form."),
                        )
                        .intent(Intent::Warning),
                    );
                    ui.add(
                        Alert::new(
                            self.t("危险", "Danger"),
                            self.t("操作失败。", "The operation failed."),
                        )
                        .intent(Intent::Danger),
                    );

                    ui.horizontal(|ui| {
                        egui_skin::body(ui, self.t("进度", "Progress"));
                        ui.add(Progress::new(self.progress).width(280.0));
                    });
                    ui.horizontal(|ui| {
                        egui_skin::caption(ui, self.t("调节进度", "Adjust progress"));
                        let mut progress = self.progress;
                        ui.add(egui::Slider::new(&mut progress, 0.0..=1.0).show_value(false));
                        self.progress = progress;
                    });

                    ui.horizontal(|ui| {
                        let tip = ui.add(Button::new(self.t("悬停查看提示", "Hover for tooltip")));
                        Tooltip::show(&tip, self.t("这是工具提示", "This is a tooltip"));
                        let pop = ui.add(Button::primary(self.t("打开气泡", "Open popover")));
                        if pop.clicked() {
                            self.popover = !self.popover;
                        }
                        let pop_title = self.t("气泡卡片", "Popover").to_string();
                        let pop_body = self
                            .t("点击外部或按 Esc 关闭。", "Press Esc to close.")
                            .to_string();
                        Popover::new(&mut self.popover, pop_title, pop_body).show(ui, &pop);
                    });

                    let footer = ui.label(
                        egui::RichText::new(format!(
                            "{} · {} · {}",
                            self.theme.as_str(),
                            self.mode.as_str(),
                            self.t("Tab 键可见焦点环", "Tab to reveal the focus ring")
                        ))
                        .size(tokens.font.xs)
                        .color(tokens.color.fg_muted),
                    );
                    if self.scroll_end {
                        footer.scroll_to_me(Some(egui::Align::BOTTOM));
                    }
                });
            });

        if submitting || submitted {
            ctx.request_repaint();
        }

        if let Some(path) = self.screenshot.clone() {
            if self.frames == 12 && !self.shot_requested {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
                self.shot_requested = true;
            }
            let images: Vec<ColorImage> = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Screenshot { image, .. } => Some((**image).clone()),
                        _ => None,
                    })
                    .collect()
            });
            if let Some(image) = images.first() {
                save_png(&path, image);
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            if self.frames > self.exit_after + 40 {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}

fn paint_glass_sample(ui: &mut egui::Ui, text: &str) {
    let tokens = painted_tokens(ui.ctx());
    let width = ui.available_width().min(520.0);
    let height = 64.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    // A striped backdrop makes the translucent fill readable. The glass itself
    // still cannot blur or refract what sits behind it.
    ui.painter()
        .rect_filled(rect, tokens.radius.lg, tokens.color.bg_sunken);
    let stripe = 18.0;
    let mut x = rect.left();
    let mut toggle = false;
    while x < rect.right() {
        if toggle {
            let band = egui::Rect::from_min_max(
                egui::pos2(x, rect.top()),
                egui::pos2((x + stripe).min(rect.right()), rect.bottom()),
            );
            ui.painter()
                .rect_filled(band, 0.0, tokens.color.brand_subtle);
        }
        toggle = !toggle;
        x += stripe;
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(6.0)), |ui| {
        GlassPanel::show(ui, |ui| {
            egui_skin::body(ui, text);
        });
    });
}

fn paint_motion_tracks(ui: &mut egui::Ui, ease_on: bool, ease_label: &str, spring_label: &str) {
    let tokens = painted_tokens(ui.ctx());
    let track_w = 280.0;
    let knob = 16.0;
    ui.horizontal(|ui| {
        egui_skin::caption(ui, ease_label);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(track_w, 20.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 10.0, tokens.color.bg_sunken);
        let t = ui.ctx().animate_bool_with_time(
            egui::Id::new("gallery_ease_demo"),
            ease_on,
            tokens.motion.slow_secs(),
        );
        let x = rect.left() + 2.0 + t * (track_w - knob - 4.0);
        ui.painter().circle_filled(
            egui::pos2(x + knob / 2.0, rect.center().y),
            knob / 2.0,
            tokens.color.brand,
        );
    });
    ui.horizontal(|ui| {
        egui_skin::caption(ui, spring_label);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(track_w, 20.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 10.0, tokens.color.bg_sunken);
        let t = ui.ctx().animate_bool_with_time(
            egui::Id::new("gallery_spring_demo"),
            ease_on,
            tokens.motion.normal_secs(),
        );
        let x = rect.left() + 2.0 + t.clamp(-0.08, 1.08) * (track_w - knob - 4.0);
        ui.painter().circle_filled(
            egui::pos2(x + knob / 2.0, rect.center().y),
            knob / 2.0,
            tokens.color.brand,
        );
    });
}

fn save_png(path: &PathBuf, image: &ColorImage) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let pixels: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
        .collect();
    if let Some(buf) =
        image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, pixels)
    {
        let _ = buf.save(path);
    }
}

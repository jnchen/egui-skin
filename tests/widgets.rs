use egui::{vec2, Context, Event, Key, PointerButton, Pos2, RawInput, Rect};
use egui_skin::{
    apply_theme, Alert, Badge, Button, Card, Checkbox, ControlSize, Divider, Input, Intent, Kbd,
    Mode, Progress, Radio, RadioGroup, Segmented, Select, SortableList, Switch, Tabs, Tag,
    TextArea, ThemeId,
};

fn run_gallery_frame(theme: ThemeId, mode: Mode) -> usize {
    let ctx = Context::default();
    apply_theme(&ctx, theme, mode);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100.0, 800.0))),
        ..Default::default()
    };

    let mut name = String::from("widget");
    let mut notes = String::from("notes");
    let mut checked = true;
    let mut radio = "B";
    let mut on = true;
    let mut select = "Red";
    let mut tab = "One";
    let mut seg = "Week";
    let mut orders = vec!["A", "B", "C"];

    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Button::primary("Primary").size(ControlSize::Md));
            ui.add(Button::new("Default"));
            ui.add(Button::ghost("Ghost"));
            ui.add(Button::text_variant("Text"));
            ui.add(Button::danger("Danger"));
            ui.add(Button::primary("Loading").loading(true));
            ui.add(Button::new("Disabled").enabled(false));
            ui.add(
                Input::new(&mut name)
                    .placeholder("Name")
                    .clearable(true)
                    .prefix("ID"),
            );
            ui.add(Input::new(&mut name).error(true));
            ui.add(TextArea::new(&mut notes).placeholder("Notes"));
            ui.add(Checkbox::new(&mut checked, "Accept"));
            ui.add(Radio::new(&mut radio, "A", "A"));
            ui.add(RadioGroup::new(&mut radio, ["A", "B", "C"]));
            ui.add(Switch::new(&mut on, "Notify"));
            ui.add(Select::new(&mut select, ["Red", "Green", "Blue"]));
            ui.add(Tabs::new(&mut tab, ["One", "Two"]));
            ui.add(Segmented::new(&mut seg, ["Day", "Week"]));
            ui.add(Badge::new("8").intent(Intent::Danger));
            ui.add(Tag::new("beta").intent(Intent::Info));
            ui.add(Kbd::new("Ctrl+K"));
            ui.add(Divider::horizontal());
            Card::show(ui, |ui| {
                ui.label("card");
            });
            ui.add(Alert::new("Info", "Body").intent(Intent::Info));
            ui.add(Alert::new("Ok", "Body").intent(Intent::Success));
            ui.add(Alert::new("Warn", "Body").intent(Intent::Warning));
            ui.add(Alert::new("Err", "Body").intent(Intent::Danger));
            ui.add(Progress::new(0.4));
            ui.add(SortableList::new(&mut orders, |ui, _row, item| {
                ui.label(*item);
            }));
        });
    });

    assert!(
        output.shapes.len() > 20,
        "{} {:?} produced too few shapes: {}",
        theme.as_str(),
        mode,
        output.shapes.len()
    );
    output.shapes.len()
}

#[test]
fn every_theme_renders_the_core_widget_set() {
    for theme in ThemeId::ALL {
        for mode in [Mode::Light, Mode::Dark] {
            let n = run_gallery_frame(theme, mode);
            assert!(n > 20);
        }
    }
}

#[test]
fn button_sizes_follow_theme_control_scale() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::ArcoDesign, Mode::Light);
    let tokens = egui_skin::current_tokens(&ctx);
    assert_eq!(tokens.size.control_sm, 28.0);
    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    let tokens = egui_skin::current_tokens(&ctx);
    assert_eq!(tokens.size.control_md, 36.0);
}

#[test]
fn pointer_press_without_frame_hook_does_not_deadlock() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        events: vec![Event::PointerButton {
            pos: Pos2::new(20.0, 20.0),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Button::primary("Save"));
        });
    });
    assert!(!output.shapes.is_empty());
}

#[test]
fn tab_without_frame_hook_does_not_deadlock() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        events: vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Button::primary("Save"));
        });
    });
    assert!(!output.shapes.is_empty());
}

fn pointer_event(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

#[test]
fn radio_selects_a_value_and_stays_selected() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut plan = "free";
    let mut rect = Rect::NOTHING;
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0));

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                rect = ui.add(Radio::new(&mut plan, "pro", "Pro")).rect;
            });
        },
    );

    let click = rect.center();
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            events: vec![Event::PointerMoved(click), pointer_event(click, true)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Radio::new(&mut plan, "pro", "Pro"));
            });
        },
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            events: vec![pointer_event(click, false)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Radio::new(&mut plan, "pro", "Pro"));
            });
        },
    );
    assert_eq!(plan, "pro");

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            events: vec![Event::PointerMoved(click), pointer_event(click, true)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Radio::new(&mut plan, "pro", "Pro"));
            });
        },
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            events: vec![pointer_event(click, false)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Radio::new(&mut plan, "pro", "Pro"));
            });
        },
    );
    assert_eq!(plan, "pro", "clicking the selected radio must not clear it");
}

#[test]
fn select_binds_the_option_value() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut city = "beijing";
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Select::new(
                    &mut city,
                    [("beijing", "北京"), ("shanghai", "上海")],
                ));
            });
        },
    );
    assert!(!output.shapes.is_empty());
    assert_eq!(city, "beijing");
}

#[derive(Clone)]
struct Task {
    title: String,
}

#[test]
fn sortable_list_renders_custom_rows() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut items = vec![
        Task {
            title: "Alpha".into(),
        },
        Task {
            title: "Beta".into(),
        },
    ];
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(SortableList::new(&mut items, |ui, row, item| {
                    item.title = format!("{}:{}", row.index, item.title.to_ascii_uppercase());
                    ui.label(&item.title);
                    ui.add(egui_skin::Button::new("Open"));
                }));
            });
        },
    );
    assert!(!output.shapes.is_empty());
    assert_eq!(items[0].title, "0:ALPHA");
}

#[test]
fn sortable_list_uses_the_available_width() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut items = vec!["wide"];
    let mut width = 0.0;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 300.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                width = ui
                    .add(SortableList::new(&mut items, |ui, _row, item| {
                        ui.label(*item);
                    }))
                    .rect
                    .width();
            });
        },
    );
    assert!(
        width > 360.0,
        "sortable list should use the available width, got {width}"
    );
}

#[test]
fn tall_sortable_row_uses_measured_height_on_first_frame() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let screen = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        ..Default::default()
    };
    let _ = ctx.run(screen.clone(), |_| {});

    let mut items = vec!["tall", "next"];
    let mut renders = 0usize;
    let mut second_top = 0.0;
    let mut list = Rect::NOTHING;
    let output = ctx.run(screen, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let response = ui.add(SortableList::new(&mut items, |ui, row, _item| {
                renders += 1;
                if row.index == 0 {
                    ui.allocate_exact_size(egui::vec2(80.0, 72.0), egui::Sense::hover());
                } else {
                    second_top = ui.max_rect().top();
                    ui.label("next");
                }
            }));
            list = response.rect;
        });
    });

    assert_eq!(renders, 2, "each row must render once on the first frame");
    assert!(
        list.height() >= 72.0,
        "list allocation must include the tall row on the first frame, got {}",
        list.height()
    );
    assert!(
        second_top >= list.top() + 72.0,
        "the following row must start below the tall row on the first frame, second_top={second_top} list={list:?}"
    );

    let tall_chrome = output.shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Rect(rect) => {
            rect.rect.height() >= 68.0 && (rect.rect.top() - list.top()).abs() < 2.0
        }
        _ => false,
    });
    assert!(
        tall_chrome,
        "row chrome must use the measured height on the first frame"
    );
}

#[test]
fn sortable_row_content_hit_target_follows_painted_position() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    let mut items = vec![0u8, 1u8];
    let mut button_rects = [Rect::NOTHING; 2];
    let mut list = Rect::NOTHING;

    let layout = |items: &mut Vec<u8>, button_rects: &mut [Rect; 2], list: &mut Rect| {
        let mut clicks = [false; 2];
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                predicted_dt: 1.0 / 60.0,
                time: Some(0.0),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    *list = ui
                        .add(SortableList::new(items, |ui, row, _item| {
                            let response = ui.add(Button::new(format!("row {}", row.index)));
                            button_rects[row.index] = response.rect;
                            clicks[row.index] = response.clicked();
                        }))
                        .rect;
                });
            },
        );
        clicks
    };
    let _ = layout(&mut items, &mut button_rects, &mut list);

    let handle = Pos2::new(list.left() + 12.0, button_rects[0].center().y);
    let drag_to = Pos2::new(handle.x, list.bottom() + 36.0);
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(1.0 / 60.0),
            events: vec![Event::PointerMoved(handle), pointer_event(handle, true)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(SortableList::new(&mut items, |ui, row, _item| {
                    let response = ui.add(Button::new(format!("row {}", row.index)));
                    button_rects[row.index] = response.rect;
                }));
            });
        },
    );
    let dragged = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(2.0 / 60.0),
            events: vec![Event::PointerMoved(drag_to)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(SortableList::new(&mut items, |ui, row, _item| {
                    let response = ui.add(Button::new(format!("row {}", row.index)));
                    button_rects[row.index] = response.rect;
                }));
            });
        },
    );

    let painted_buttons: Vec<Rect> = dragged
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.rect.width() > 40.0
                    && rect.rect.width() < 120.0
                    && rect.rect.height() > 20.0
                    && rect.rect.height() < 40.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect();
    let painted = painted_buttons
        .iter()
        .copied()
        .max_by(|a, b| a.center().y.total_cmp(&b.center().y))
        .expect("dragged frame should paint the row buttons");
    assert!(
        painted.center().y > button_rects[0].center().y + 8.0,
        "the dragged row button should paint below its layout slot, painted={painted:?} local={:?}",
        button_rects[0]
    );
    let probe = painted.center();
    assert!(
        !button_rects[0].contains(probe),
        "the probe must sit outside the dragged row's unshifted layout slot, probe={probe:?} local={:?}",
        button_rects[0]
    );

    // Hit-testing uses the previous frame. The pointer is over the painted
    // button of the dragged row, which has left its original layout slot.
    let mut row0_hit = false;
    let mut row1_hit = false;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(3.0 / 60.0),
            events: vec![Event::PointerMoved(probe)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(SortableList::new(&mut items, |ui, row, _item| {
                    let response = ui.add(Button::new(format!("row {}", row.index)));
                    button_rects[row.index] = response.rect;
                    if row.index == 0 {
                        row0_hit = response.contains_pointer();
                    } else {
                        row1_hit = response.contains_pointer();
                    }
                }));
            });
        },
    );
    assert!(
        row0_hit && !row1_hit,
        "the dragged row must own the pointer at its painted button, probe={probe:?} row0={row0_hit} row1={row1_hit} local={button_rects:?}"
    );
}

fn text_top(output: &egui::FullOutput, label: &str) -> f32 {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos.y),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing painted label {label}"))
}

#[test]
fn sortable_reorder_keeps_painted_positions_across_the_drop() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 320.0));
    let mut items = vec!["AAA", "BBB", "CCC"];
    let mut list = Rect::NOTHING;
    let mut label_y = [0.0; 3];

    let show = |ctx: &Context, items: &mut Vec<&str>, list: &mut Rect, label_y: &mut [f32; 3]| {
        egui::CentralPanel::default().show(ctx, |ui| {
            *list = ui
                .add(SortableList::new(items, |ui, row, item| {
                    let response = ui.label(*item);
                    label_y[row.index] = response.rect.top();
                }))
                .rect;
        });
    };

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut list, &mut label_y),
    );

    let handle = Pos2::new(list.left() + 12.0, label_y[0] + 6.0);
    let drag_to = Pos2::new(handle.x, list.bottom() - 4.0);
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(1.0 / 60.0),
            events: vec![Event::PointerMoved(handle), pointer_event(handle, true)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut list, &mut label_y),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(2.0 / 60.0),
            events: vec![Event::PointerMoved(drag_to)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut list, &mut label_y),
    );
    let released = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(3.0 / 60.0),
            events: vec![pointer_event(drag_to, false)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut list, &mut label_y),
    );
    assert_eq!(items, ["BBB", "CCC", "AAA"]);
    let before = [
        text_top(&released, "AAA"),
        text_top(&released, "BBB"),
        text_top(&released, "CCC"),
    ];

    let next = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(4.0 / 60.0),
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut list, &mut label_y),
    );
    let after = [
        text_top(&next, "AAA"),
        text_top(&next, "BBB"),
        text_top(&next, "CCC"),
    ];
    for (label, (prev, now)) in ["AAA", "BBB", "CCC"]
        .into_iter()
        .zip(before.into_iter().zip(after))
    {
        assert!(
            (now - prev).abs() < 8.0,
            "{label} jumped across the drop: release y={prev:.1}, next frame y={now:.1}"
        );
    }
}

fn global_rect(ctx: &Context, response: &egui::Response) -> Rect {
    ctx.layer_transform_to_global(response.layer_id)
        .map(|to_global| to_global * response.rect)
        .unwrap_or(response.rect)
}

#[test]
fn sortable_row_overlay_anchors_to_the_painted_widget() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(420.0, 360.0));
    let mut items = vec![0u8, 1u8];
    let mut selected = "one";
    let mut list = Rect::NOTHING;
    let mut select_resp: Option<egui::Response> = None;
    let show = |ctx: &Context,
                items: &mut Vec<u8>,
                selected: &mut &str,
                list: &mut Rect,
                select_resp: &mut Option<egui::Response>| {
        egui::CentralPanel::default().show(ctx, |ui| {
            *list = ui
                .add(SortableList::new(items, |ui, _row, item| {
                    if *item == 0 {
                        *select_resp = Some(ui.add(
                            Select::new(selected, [("one", "One"), ("two", "Two")]).width(120.0),
                        ));
                    } else {
                        ui.label("other");
                    }
                }))
                .rect;
        });
    };

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let local = select_resp.as_ref().unwrap().rect;
    let handle = Pos2::new(list.left() + 12.0, local.center().y);
    // Stay inside the first row so the release does not reorder the items.
    let drag_to = Pos2::new(handle.x, handle.y + 18.0);
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(1.0 / 60.0),
            events: vec![Event::PointerMoved(handle), pointer_event(handle, true)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(2.0 / 60.0),
            events: vec![Event::PointerMoved(drag_to)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(2.5 / 60.0),
            events: vec![pointer_event(drag_to, false)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );

    let painted = global_rect(&ctx, select_resp.as_ref().unwrap());
    assert!(
        (painted.top() - local.top()).abs() > 4.0,
        "the select must be painted away from its layout slot, painted={painted:?} local={local:?}"
    );
    let click = painted.center();
    // Freeze the springs so the row stays visually shifted while the popup opens.
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(3.0 / 60.0),
            events: vec![Event::PointerMoved(click)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(3.5 / 60.0),
            events: vec![pointer_event(click, true)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(4.0 / 60.0),
            events: vec![pointer_event(click, false)],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(5.0 / 60.0),
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let opened = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(6.0 / 60.0),
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let painted = global_rect(&ctx, select_resp.as_ref().unwrap());
    let local = select_resp.as_ref().unwrap().rect;
    let popup = opened
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if (rect.rect.left() - local.left()).abs() < 1.0
                    && (rect.rect.width() - local.width()).abs() < 1.0
                    && rect.rect.height() > 60.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .next()
        .expect("select popup rect");
    assert!(
        (painted.top() - local.top()).abs() > 4.0,
        "the select must still be painted away from its layout slot, painted={painted:?} local={local:?}"
    );
    assert!(
        popup.top() > painted.bottom() && popup.top() < painted.bottom() + 16.0,
        "select popup must open under the painted control, popup={popup:?} painted={painted:?} local={local:?}"
    );

    // Press a point on the painted select that sits outside the unshifted slot.
    let painted_only = Pos2::new(painted.center().x, painted.bottom() - 2.0);
    assert!(
        painted.contains(painted_only) && !local.contains(painted_only),
        "press must be on the painted select and outside its layout slot, press={painted_only:?} painted={painted:?} local={local:?}"
    );
    let pressed = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 0.0,
            time: Some(7.0 / 60.0),
            events: vec![
                Event::PointerMoved(painted_only),
                pointer_event(painted_only, true),
            ],
            ..Default::default()
        },
        |ctx| show(ctx, &mut items, &mut selected, &mut list, &mut select_resp),
    );
    let popup_still_open = pressed.shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Text(text) => text.galley.text() == "Two",
        _ => false,
    });
    assert!(
        popup_still_open,
        "pressing the painted select must not count as an outside click"
    );
}

#[test]
fn sortable_list_does_not_overlap_the_following_widget() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut items = vec!["A", "B"];
    let mut list = Rect::NOTHING;
    let mut after = Rect::NOTHING;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                list = ui
                    .add(SortableList::new(&mut items, |ui, _row, item| {
                        ui.label(*item);
                    }))
                    .rect;
                after = ui.add(Button::new("after")).rect;
            });
        },
    );
    assert!(
        after.top() + 0.5 >= list.bottom(),
        "widget after the list must start below it, list={list:?} after={after:?}"
    );
}

#[test]
fn cjk_font_helper_installs_without_private_modules() {
    let ctx = Context::default();
    let _ = egui_skin::install_cjk_fonts(&ctx);
}

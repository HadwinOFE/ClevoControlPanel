use super::components::*;
use super::*;
pub(super) fn lighting_view(s: &AppState, t: AppTheme) -> El {
    let preview_stage = glass_card(t)
        .px(16.0)
        .py(12.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_keyboard(if s.kb.is_powered { t.accent } else { t.text_muted }, 16.0),
                    s.kb.is_powered,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("键盘背光实时预览").font(FONT_MODE_TITLE).color(t.text))
                        .child(
                            text(if !s.kb.is_powered {
                                "背光已关闭".to_string()
                            } else if s.capabilities.supports_rgb_keyboard {
                                format!("整区 RGB · 当前亮度 {}%", s.kb.brightness * 25)
                            } else {
                                format!("单色背光 · 当前亮度 {}%", s.kb.brightness * 25)
                            })
                            .font(FONT_CAPTION)
                            .color(t.text_muted),
                        ),
                )
                .child(switch_control(
                    "kb-power-switch",
                    "键盘背光",
                    s.kb.is_powered,
                    s,
                    t,
                    |st, on| st.set_kb_power(on),
                )),
        )
        .child(keyboard_preview_deck(
            s.kb.is_powered,
            s.kb.brightness,
            s.live_left,
            s.live_mid,
            s.live_right,
        ));

    let mut brightness_row = row().w_full().gap(6.0);
    for lvl in 0..=4u8 {
        let active = s.kb.brightness == lvl;
        let label = match lvl {
            0 => "关",
            1 => "25%",
            2 => "50%",
            3 => "75%",
            _ => "100%",
        };
        brightness_row = brightness_row.child(
            pill_button(
                match lvl {
                    0 => "bright-0",
                    1 => "bright-1",
                    2 => "bright-2",
                    3 => "bright-3",
                    _ => "bright-4",
                },
                label,
                active,
                t,
                move |st| st.set_kb_brightness(lvl),
            )
            .grow(1.0),
        );
    }

    let brightness_section = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_sun(t.accent, 16.0),
                    s.kb.brightness > 0,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("背光亮度").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text(format!("四档调光 · 当前 {}%", s.kb.brightness * 25))
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                ),
        )
        .child(brightness_row)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(text("暗").font(FONT_MICRO).color(t.text_muted))
                .child(glass_slider(
                    "kb-bright-slider",
                    "键盘背光亮度",
                    f32::from(s.kb.brightness) / 4.0,
                    t.accent,
                    s,
                    t,
                    |st, r, _| {
                        let lvl = (r.clamp(0.0, 1.0) * 4.0).round() as u8;
                        st.set_kb_brightness(lvl);
                    },
                ))
                .child(text("亮").font(FONT_MICRO).color(t.text_muted)),
        );

    let mut sleep_row = row().w_full().gap(6.0);
    for (key, label, secs) in [
        ("kb-sleep-0", "常亮", 0),
        ("kb-sleep-30", "30s", 30),
        ("kb-sleep-60", "1m", 60),
        ("kb-sleep-180", "3m", 180),
        ("kb-sleep-300", "5m", 300),
    ] {
        sleep_row = sleep_row.child(
            pill_button(
                key,
                label,
                s.kb.sleep_timeout_seconds == secs,
                t,
                move |st| st.set_kb_sleep_timeout(secs),
            )
            .grow(1.0),
        );
    }

    let sleep_section = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_quiet(
                        if s.kb.sleep_timeout_seconds > 0 {
                            t.accent
                        } else {
                            t.text_muted
                        },
                        16.0,
                    ),
                    s.kb.sleep_timeout_seconds > 0,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("背光自动休眠").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text("无键盘操作自动熄灭")
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                ),
        )
        .child(sleep_row);

    if !s.capabilities.supports_rgb_keyboard {
        return col()
            .w_full()
            .gap(16.0)
            .child(preview_stage)
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .child(
                        glass_card(t)
                            .grow(1.0)
                            .min_w(0.0)
                            .padding(18.0)
                            .child(brightness_section),
                    )
                    .child(
                        glass_card(t)
                            .grow(1.0)
                            .min_w(0.0)
                            .padding(18.0)
                            .child(sleep_section),
                    ),
            );
    }

    let mut effects_row = row().w_full().gap(6.0);
    for mode in RgbEffectMode::UI_MODES {
        let active = s.kb.mode == mode;
        effects_row = effects_row.child(
            pill_button(
                match mode {
                    RgbEffectMode::Static => "fx-static",
                    RgbEffectMode::Breath => "fx-breath",
                    RgbEffectMode::Cycle => "fx-cycle",
                    RgbEffectMode::Wave => "fx-wave",
                    RgbEffectMode::Flash => "fx-flash",
                    _ => "fx-other",
                },
                mode.label(),
                active,
                t,
                move |st| st.set_kb_effect(mode),
            )
            .grow(1.0),
        );
    }

    let effects_section = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_sparkle(t.accent, 16.0),
                    s.kb.mode != RgbEffectMode::Static,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("灯效模式").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text("静态常亮 / 动态流光")
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                ),
        )
        .child(effects_row);

    let left_unified_card = glass_card(t)
        .grow(46.0)
        .min_w(0.0)
        .px(18.0)
        .py(14.0)
        .gap(11.0)
        .child(brightness_section)
        .child(el().w_full().h(1.0).fill(t.border))
        .child(effects_section)
        .child(el().w_full().h(1.0).fill(t.border))
        .child(sleep_section);

    let preset_rows: [[(&str, RgbColor); 8]; 2] = [
        [
            ("color-red", RgbColor::new(255, 24, 24)),
            ("color-coral", RgbColor::new(255, 72, 48)),
            ("color-orange", RgbColor::new(255, 128, 0)),
            ("color-amber", RgbColor::AMBER),
            ("color-yellow", RgbColor::new(255, 235, 30)),
            ("color-lime", RgbColor::new(140, 255, 40)),
            ("color-green", RgbColor::GREEN),
            ("color-mint", RgbColor::new(0, 255, 175)),
        ],
        [
            ("color-cyan", RgbColor::CYAN),
            ("color-sky", RgbColor::new(40, 160, 255)),
            ("color-blue", RgbColor::BLUE),
            ("color-indigo", RgbColor::new(96, 56, 255)),
            ("color-purple", RgbColor::PURPLE),
            ("color-magenta", RgbColor::new(255, 48, 192)),
            ("color-pink", RgbColor::new(255, 110, 170)),
            ("color-white", RgbColor::WHITE),
        ],
    ];
    let mut color_grid = col().w_full().gap(10.0);
    for row_items in preset_rows {
        let mut color_row = row().w_full().justify_between().center_y();
        for (key, c) in row_items {
            let selected = s.kb.left_color == c;
            let swatch = rgb_to_linear_color(c, 1.0);
            color_row = color_row.child(
                el().key(key)
                    .role("button")
                    .label(key)
                    .focusable(true)
                    .size(
                        if selected { 28.0 } else { 24.0 },
                        if selected { 28.0 } else { 24.0 },
                    )
                    .radius(14.0)
                    .fill(swatch)
                    .border(
                        if selected { 2.5 } else { 1.0 },
                        if selected { t.text } else { t.border },
                    )
                    .press_scale(0.90)
                    .motion(spring_press())
                    .on_press(move |st: &mut AppState| st.set_kb_color(c)),
            );
        }
        color_grid = color_grid.child(color_row);
    }

    let cur = s.kb.left_color;
    let cur_hex = format!("#{:02X}{:02X}{:02X}", cur.r, cur.g, cur.b);
    let cur_swatch = rgb_to_linear_color(cur, 1.0);

    let make_rgb_slider = |key: &'static str,
                           ch_label: &'static str,
                           a11y_label: &'static str,
                           val: u8,
                           tint: Color,
                           channel: u8| {
        let ratio = (f32::from(val) / 255.0).clamp(0.0, 1.0);
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(
                el().w(14.0)
                    .child(text(ch_label).font(FONT_MONO_VAL).color(tint)),
            )
            .child(glass_slider(
                key,
                a11y_label,
                ratio,
                tint,
                s,
                t,
                move |st, r, commit| {
                    let v = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
                    let mut next = st.kb.left_color;
                    match channel {
                        0 => next.r = v,
                        1 => next.g = v,
                        _ => next.b = v,
                    }
                    st.preview_kb_color(next, commit);
                },
            ))
            .child(
                el().w(28.0)
                    .child(text(format!("{val}")).font(FONT_MONO_VAL).color(t.text_muted)),
            )
    };

    let make_step_btn = |key: &'static str, sym: &'static str, delta: i8| {
        el().key(key)
            .role("button")
            .label(sym)
            .focusable(true)
            .size(26.0, 26.0)
            .radius(7.0)
            .center()
            .hover(t.hover_tint)
            .press_scale(0.92)
            .motion(motion::SNAPPY)
            .on_press(move |st: &mut AppState| st.step_kb_speed(delta))
            .child(text(sym).font(FONT_CARD_TITLE).color(t.text_muted))
    };

    let speed_stepper = row()
        .h(28.0)
        .padding(1.0)
        .radius(9.0)
        .fill(t.surface_alt)
        .border(1.0, t.border)
        .center_y()
        .child(make_step_btn("fx-speed-dec", "-", -1))
        .child(el().size(1.0, 14.0).fill(t.border))
        .child(
            el().w(26.0)
                .h(26.0)
                .center()
                .child(text(format!("{}", s.kb.speed)).font(FONT_MONO_VAL).color(t.text)),
        )
        .child(el().size(1.0, 14.0).fill(t.border))
        .child(make_step_btn("fx-speed-inc", "+", 1));

    let right_unified_card = glass_card(t)
        .grow(54.0)
        .min_w(0.0)
        .px(18.0)
        .py(14.0)
        .gap(11.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(icon_palette(t.accent, 16.0), true, t))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("预设色彩与 RGB").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text("16 色精选与三通道精细调色")
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                )
                .child(
                    row()
                        .px(8.0)
                        .py(4.0)
                        .gap(6.0)
                        .radius(9.0)
                        .fill(t.surface_alt)
                        .border(1.0, t.border)
                        .center_y()
                        .child(
                            el().size(14.0, 14.0)
                                .radius(4.0)
                                .fill(cur_swatch)
                                .border(1.0, t.border),
                        )
                        .child(text(cur_hex).font(FONT_MONO_VAL).color(t.text)),
                ),
        )
        .child(color_grid)
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text("动效速率").font(FONT_CARD_TITLE).color(t.text))
                        .child(el().grow(1.0))
                        .child(speed_stepper),
                )
                .child(
                    row()
                        .w_full()
                        .gap(10.0)
                        .center_y()
                        .child(text("慢").font(FONT_MICRO).color(t.text_muted))
                        .child(glass_slider(
                            "kb-speed-slider",
                            "灯效速率",
                            f32::from(s.kb.speed.saturating_sub(1)) / 9.0,
                            t.accent,
                            s,
                            t,
                            |st, r, _| {
                                let spd = 1 + (r.clamp(0.0, 1.0) * 9.0).round() as u8;
                                st.set_kb_speed(spd);
                            },
                        ))
                        .child(text("快").font(FONT_MICRO).color(t.text_muted)),
                ),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(3.0)
                .child(text("自定义 RGB 通道").font(FONT_CAPTION).color(t.text_muted))
                .child(make_rgb_slider(
                    "kb-rgb-r",
                    "R",
                    "红色通道",
                    cur.r,
                    rgb_to_linear_color(RgbColor::new(238, 68, 68), 1.0),
                    0,
                ))
                .child(make_rgb_slider(
                    "kb-rgb-g",
                    "G",
                    "绿色通道",
                    cur.g,
                    rgb_to_linear_color(RgbColor::new(34, 197, 94), 1.0),
                    1,
                ))
                .child(make_rgb_slider(
                    "kb-rgb-b",
                    "B",
                    "蓝色通道",
                    cur.b,
                    rgb_to_linear_color(RgbColor::new(45, 136, 255), 1.0),
                    2,
                )),
        );

    col()
        .w_full()
        .gap(13.0)
        .child(preview_stage)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .child(left_unified_card)
                .child(right_unified_card),
        )
}


use super::components::*;
use super::*;
/// Wave 4 "散热" turbine bay: sleek 44px full-pill fan switcher + two calm unified hero cards
/// (interactive live-spinning dual turbines + Turbo & thermal cutoff on left; offset slider +
/// EC thermal curve on right), finishing cleanly above the bottom dock.
pub(super) fn cooling_view(s: &AppState, t: AppTheme) -> El {
    let fan_modes = [
        ModeSlot {
            mode: FanMode::Auto,
            key: "fan-auto",
            label: FanMode::Auto.label(),
            tint_id: 1.0,
            tint_color: t.mode_eco,
            icon_fn: icon_sparkle,
        },
        ModeSlot {
            mode: FanMode::Maximum,
            key: "fan-max",
            label: FanMode::Maximum.label(),
            tint_id: 3.0,
            tint_color: t.mode_perf,
            icon_fn: icon_fan,
        },
        ModeSlot {
            mode: FanMode::Silent,
            key: "fan-silent",
            label: FanMode::Silent.label(),
            tint_id: 0.0,
            tint_color: t.mode_quiet,
            icon_fn: icon_wind,
        },
        ModeSlot {
            mode: FanMode::Noiseless,
            key: "fan-noiseless",
            label: FanMode::Noiseless.label(),
            tint_id: 0.0,
            tint_color: t.mode_quiet,
            icon_fn: icon_quiet,
        },
    ];

    let mode_bar = segmented_mode_bar(
        "fan-mode-bar",
        "fan-lens-layer",
        "fan-lens-spacer",
        "fan-lens",
        fan_modes.to_vec(),
        s.fan_mode,
        s.fan_drag_frac,
        t,
        |st| st.fan_drag_frac,
        |st, v| st.fan_drag_frac = v,
        |st, m| st.set_fan_mode(m),
        |st| st.fan_mode,
    );

    let mut header_bar = el()
        .w_full()
        .h(44.0)
        .child(row().w_full().h_full().center().child(mode_bar));
    if s.capabilities.supports_anti_dust {
        let anti_dust_btn = row()
            .key("fan-anti-dust")
            .role("button")
            .label("风扇除尘")
            .focusable(true)
            .h(36.0)
            .px(14.0)
            .gap(6.0)
            .center_y()
            .radius(18.0)
            .gradient(t.glass_top, t.glass_bottom)
            .border(1.0, t.border)
            .hover(t.hover_tint)
            .press_scale(0.95)
            .motion(spring_press())
            .on_press(|st: &mut AppState| st.trigger_anti_dust())
            .child(icon_anti_dust(t.text_muted, 14.5))
            .child(text("风扇除尘").font(FONT_CAPTION).color(t.text));
        header_bar = header_bar.child(
            row()
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .center_y()
                .child(anti_dust_btn),
        );
    }

    let left_hero = glass_card(t)
        .grow(48.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text("双涡轮与强冷控制").font(FONT_MODE_TITLE).color(t.text))
                .child(el().grow(1.0))
                .child(fan_anim_segmented(
                    "cooling-fan-anim-track",
                    "cooling-fan-anim-dynamic",
                    "cooling-fan-anim-static",
                    38.0,
                    20.0,
                    2.0,
                    2.0,
                    24.0,
                    9.0,
                    7.0,
                    FONT_MICRO,
                    FONT_MICRO,
                    s,
                    t,
                ))
                .child(
                    text(if s.turbo_fan {
                        "点击退强冷"
                    } else {
                        "点击强冷"
                    })
                    .font(FONT_CAPTION)
                    .color(if s.turbo_fan {
                        t.mode_perf
                    } else {
                        t.text_muted
                    }),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(turbine_fan_gauge(
                    "cooling-fan-cpu",
                    "cooling-rotor-cpu",
                    "CPU 风扇",
                    s.telemetry.fan1_rpm,
                    s.telemetry.fan1_duty_percent,
                    s.turbo_fan,
                    s.fan_animation,
                    124.0,
                    t,
                    |st, tx| {
                        st.toggle_turbo();
                        tx.animated();
                    },
                ))
                .child(turbine_fan_gauge(
                    "cooling-fan-gpu",
                    "cooling-rotor-gpu",
                    "GPU 风扇",
                    s.telemetry.fan2_rpm,
                    s.telemetry.fan2_duty_percent,
                    s.turbo_fan,
                    s.fan_animation,
                    124.0,
                    t,
                    |st, tx| {
                        st.toggle_turbo();
                        tx.animated();
                    },
                )),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_fan(
                        if s.turbo_fan {
                            t.mode_perf
                        } else {
                            t.text_muted
                        },
                        16.0,
                    ),
                    s.turbo_fan,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("Turbo 强冷").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text("高负载瞬时满速降温")
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                )
                .child(switch_control(
                    "turbo-switch",
                    "Turbo 强冷",
                    s.turbo_fan,
                    s,
                    t,
                    |st, on| st.set_turbo_fan(on),
                )),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_shield(
                        if s.emergency_cooling_enabled {
                            t.accent
                        } else {
                            t.text_muted
                        },
                        16.0,
                    ),
                    s.emergency_cooling_enabled,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("高温应急熔断").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text(if s.emergency_active {
                                "应急强冷触发中".to_string()
                            } else {
                                format!(
                                    "CPU ≥ {}°C 或 GPU ≥ {}°C 自动介入",
                                    s.thermal_profile.cpu_hot_c, s.thermal_profile.gpu_hot_c
                                )
                            })
                            .font(FONT_CAPTION)
                            .color(if s.emergency_active {
                                t.danger
                            } else {
                                t.text_muted
                            }),
                        ),
                )
                .child(switch_control(
                    "emergency-cooling-switch",
                    "高温应急强冷",
                    s.emergency_cooling_enabled,
                    s,
                    t,
                    |st, on| st.set_emergency_cooling(on),
                )),
        );

    let right_hero = glass_card(t)
        .grow(52.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(
                            text(if s.custom_curve_active {
                                format!("自定义曲线 · 偏移 +{}%", s.fan_offset)
                            } else {
                                format!("转速偏移 +{}%", s.fan_offset)
                            })
                            .font(FONT_MODE_TITLE)
                            .color(t.text),
                        )
                        .child(
                            text(if s.custom_curve_active {
                                "拖动曲线节点自由塑形，或用滑块切回全局偏移"
                            } else {
                                "拖动滑块全局加减，或直接拖动下方曲线节点"
                            })
                            .font(FONT_CAPTION)
                            .color(t.text_muted),
                        ),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(pill_button("offset-dec", "-10%", false, t, |st| {
                            st.step_fan_offset(-10)
                        }))
                        .child(pill_button(
                            "offset-zero",
                            "0%",
                            s.fan_offset == 0,
                            t,
                            |st| st.step_fan_offset(-100),
                        ))
                        .child(pill_button("offset-inc", "+10%", false, t, |st| {
                            st.step_fan_offset(10)
                        })),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(text("0%").font(FONT_MICRO).color(t.text_muted))
                .child(glass_slider(
                    "fan-offset-slider",
                    "风扇转速偏移",
                    f32::from(s.fan_offset) / 100.0,
                    t.accent,
                    s,
                    t,
                    |st, r, commit| {
                        let pct = (r.clamp(0.0, 1.0) * 100.0).round() as u8;
                        st.preview_fan_offset(pct, commit);
                    },
                ))
                .child(text("100%").font(FONT_MICRO).color(t.text_muted)),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(fan_offset_curve_section(s, t));

    col()
        .w_full()
        .gap(16.0)
        .child(header_bar)
        .child(
            row()
                .w_full()
                .h(432.0)
                .gap(16.0)
                .child(left_hero)
                .child(right_hero),
        )
}


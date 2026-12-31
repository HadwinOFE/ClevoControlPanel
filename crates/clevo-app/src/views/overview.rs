use super::components::*;
use super::*;
/// Wave 4 "概览" hardware cockpit: sleek 44px full-pill power switcher + two spacious, unified
/// side-by-side hero cards (Thermal Dials + Live Trend on left; Live-Spinning Dual Turbines +
/// Circular Load Rings + Graphical Power Cell on right), finishing cleanly above the bottom dock.
pub(super) fn performance_view(s: &AppState, t: AppTheme) -> El {
    let all_modes = [
        ModeSlot {
            mode: PowerMode::Quiet,
            key: "power-quiet",
            label: PowerMode::Quiet.label(),
            tint_id: 0.0,
            tint_color: t.mode_quiet,
            icon_fn: icon_quiet,
        },
        ModeSlot {
            mode: PowerMode::PowerSaving,
            key: "power-saving",
            label: PowerMode::PowerSaving.label(),
            tint_id: 1.0,
            tint_color: t.mode_eco,
            icon_fn: icon_leaf,
        },
        ModeSlot {
            mode: PowerMode::Entertainment,
            key: "power-entertainment",
            label: PowerMode::Entertainment.label(),
            tint_id: 2.0,
            tint_color: t.mode_balance,
            icon_fn: icon_gauge,
        },
        ModeSlot {
            mode: PowerMode::Performance,
            key: "power-performance",
            label: PowerMode::Performance.label(),
            tint_id: 3.0,
            tint_color: t.mode_perf,
            icon_fn: icon_bolt,
        },
    ];
    let mut modes: Vec<ModeSlot<PowerMode>> = all_modes
        .into_iter()
        .filter(|slot| s.capabilities.supports_power_mode(slot.mode))
        .collect();
    if modes.is_empty() {
        modes = all_modes.to_vec();
    }

    let mode_bar = segmented_mode_bar(
        "power-mode-bar",
        "mode-lens-layer",
        "mode-lens-spacer",
        "mode-lens",
        modes,
        s.power_mode,
        s.power_drag_frac,
        t,
        |st| st.power_drag_frac,
        |st, v| st.power_drag_frac = v,
        |st, m| st.set_power_mode(m),
        |st| st.power_mode,
    );

    let turbo_quick_pill = row()
        .key("perf-turbo-pill")
        .role("button")
        .label("一键 Turbo 强冷")
        .focusable(true)
        .h(36.0)
        .px(14.0)
        .gap(7.0)
        .center_y()
        .radius(18.0)
        .gradient(
            if s.turbo_fan {
                t.mode_perf.alpha(if t.dark { 0.28 } else { 0.16 })
            } else {
                t.glass_top
            },
            if s.turbo_fan {
                t.mode_perf.alpha(if t.dark { 0.14 } else { 0.08 })
            } else {
                t.glass_bottom
            },
        )
        .border(
            1.0,
            if s.turbo_fan {
                t.mode_perf.alpha(0.65)
            } else {
                t.border
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.95)
        .motion(spring_press())
        .on_press_tx(|st: &mut AppState, tx| {
            st.toggle_turbo();
            tx.animated();
        })
        .child(icon_fan(
            if s.turbo_fan {
                t.mode_perf
            } else {
                t.text_muted
            },
            14.5,
        ))
        .child(
            text(if s.turbo_fan {
                "Turbo 运行中"
            } else {
                "Turbo 强冷"
            })
            .font(if s.turbo_fan {
                FONT_MONO_VAL
            } else {
                FONT_CAPTION
            })
            .color(if s.turbo_fan { t.mode_perf } else { t.text }),
        );

    let header_bar = el()
        .w_full()
        .h(44.0)
        .child(row().w_full().h_full().center().child(mode_bar))
        .child(
            row()
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .center_y()
                .child(turbo_quick_pill),
        );

    let (_, _, cpu_status, gpu_status) = thermal_tints(s, t);
    let gpu_temp_opt = s.telemetry.is_gpu_active.then_some(s.telemetry.gpu_temp_c);

    // Left Hero Card: 270° CPU & GPU Thermal Dials + Real-Time Temperature Trend
    let left_hero = glass_card(t)
        .grow(50.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(13.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("温控仪表与趋势").font(FONT_MODE_TITLE).color(t.text))
                .child(el().grow(1.0))
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(if s.emergency_active {
                            t.danger
                        } else if s.emergency_cooling_enabled {
                            t.success
                        } else {
                            t.text_muted
                        }))
                        .child(
                            text(if s.emergency_active {
                                "应急强冷触发"
                            } else if s.emergency_cooling_enabled {
                                "高温保护监控中"
                            } else {
                                "高温保护关闭"
                            })
                            .font(FONT_CAPTION)
                            .color(if s.emergency_active {
                                t.danger
                            } else {
                                t.text_muted
                            }),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_around()
                .center_y()
                .child(thermal_dial_gauge(
                    "CPU",
                    Some(s.telemetry.cpu_temp_c),
                    cpu_status,
                    124.0,
                    t,
                ))
                .child(thermal_dial_gauge(
                    "GPU",
                    gpu_temp_opt,
                    gpu_status,
                    124.0,
                    t,
                )),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(temp_trend_section(s, t));

    // Right Hero Card: Live-Spinning Dual Turbines + Circular RAM/CPU Rings + Graphical Power Cell
    let cpu_load_tint = if s.cpu_load >= 80.0 {
        t.warning
    } else {
        t.mode_balance
    };
    let cooling_policy = if s.turbo_fan {
        "Turbo 满速".to_string()
    } else if s.fan_offset > 0 {
        format!("{} +{}%", s.fan_mode.label(), s.fan_offset)
    } else {
        format!("{}温控", s.fan_mode.label())
    };

    let right_hero = glass_card(t)
        .grow(50.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(13.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("双涡轮散热与系统").font(FONT_MODE_TITLE).color(t.text))
                .child(el().grow(1.0))
                .child(
                    text("点击涡轮调速 ›")
                        .font(FONT_CAPTION)
                        .color(t.text_muted),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(turbine_fan_gauge(
                    "turbine-cpu",
                    "turbine-rotor-cpu",
                    "CPU 风扇",
                    s.telemetry.fan1_rpm,
                    s.telemetry.fan1_duty_percent,
                    s.turbo_fan,
                    s.fan_animation,
                    120.0,
                    t,
                    |st, tx| {
                        st.select_tab(Tab::Cooling);
                        tx.animated();
                    },
                ))
                .child(turbine_fan_gauge(
                    "turbine-gpu",
                    "turbine-rotor-gpu",
                    "GPU 风扇",
                    s.telemetry.fan2_rpm,
                    s.telemetry.fan2_duty_percent,
                    s.turbo_fan,
                    s.fan_animation,
                    120.0,
                    t,
                    |st, tx| {
                        st.select_tab(Tab::Cooling);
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
                .child(mini_ring_gauge(
                    "内存占用",
                    &format!("{:.1} / {:.0} GB", s.ram_used_gb, s.ram_total_gb),
                    &format!("{:.0}%", s.ram_percent),
                    (s.ram_percent / 100.0) as f32,
                    t.accent,
                    t,
                ))
                .child(el().size(1.0, 34.0).fill(t.border))
                .child(mini_ring_gauge(
                    "CPU 负载",
                    &format!("{}策略", s.power_mode.label()),
                    &format!("{:.0}%", s.cpu_load),
                    (s.cpu_load / 100.0) as f32,
                    cpu_load_tint,
                    t,
                )),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .center_y()
                .child(power_cell_indicator(s.on_battery, s.battery_percent, t))
                .child(el().grow(1.0))
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(
                            col()
                                .gap(2.0)
                                .child(text("散热策略").font(FONT_CAPTION).color(t.text_muted))
                                .child(
                                    text(cooling_policy).font(FONT_MONO_VAL).color(
                                        if s.turbo_fan { t.mode_perf } else { t.text },
                                    ),
                                ),
                        )
                        .child(el().size(1.0, 24.0).fill(t.border))
                        .child(
                            col()
                                .gap(2.0)
                                .child(text("刷新率").font(FONT_CAPTION).color(t.text_muted))
                                .child(
                                    text(format!("{} Hz", s.refresh_hz))
                                        .font(FONT_MONO_VAL)
                                        .color(t.text),
                                ),
                        ),
                ),
        );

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


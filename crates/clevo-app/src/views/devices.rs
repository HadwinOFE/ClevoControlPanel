use super::components::*;
use super::*;
/// Wave 4 "设备" tab: two calm, unified side-by-side hero cards (no nested card clutter, no
/// bottom peeking banner behind the floating dock).
pub(super) fn devices_view(s: &AppState, t: AppTheme) -> El {
    let mut left_card = glass_card(t)
        .grow(52.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(13.0)
        .child(text("输入 · 电池 · 显卡").font(FONT_MODE_TITLE).color(t.text))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(
                    icon_touchpad(
                        if s.touchpad_enabled {
                            t.accent
                        } else {
                            t.text_muted
                        },
                        16.0,
                    ),
                    s.touchpad_enabled,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("精确触控板").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text(if s.touchpad_enabled { "已启用" } else { "已禁用" })
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                )
                .child(switch_control(
                    "touchpad-switch",
                    "精确触控板",
                    s.touchpad_enabled,
                    s,
                    t,
                    |st, on| st.set_touchpad_enabled(on),
                )),
        );

    if s.kb_hw.fn_lock_supported || s.kb_hw.win_disable_supported || s.kb_hw.win_fn_swap_supported
    {
        let mut hw_keys = row().w_full().gap(6.0);
        if s.kb_hw.fn_lock_supported {
            hw_keys = hw_keys.child(
                pill_button("kb-fn-lock", "Fn 锁定", s.kb_hw.fn_lock, t, |st| {
                    st.toggle_fn_lock()
                })
                .grow(1.0),
            );
        }
        if s.kb_hw.win_disable_supported {
            hw_keys = hw_keys.child(
                pill_button(
                    "kb-win-disable",
                    "禁用 Win 键",
                    s.kb_hw.win_disabled,
                    t,
                    |st| st.toggle_win_disable(),
                )
                .grow(1.0),
            );
        }
        if s.kb_hw.win_fn_swap_supported {
            hw_keys = hw_keys.child(
                pill_button(
                    "kb-win-fn-swap",
                    "Win / Fn 互换",
                    s.kb_hw.win_fn_swapped,
                    t,
                    |st| st.toggle_win_fn_swap(),
                )
                .grow(1.0),
            );
        }
        let any_kb_hw = s.kb_hw.fn_lock || s.kb_hw.win_disabled || s.kb_hw.win_fn_swapped;
        left_card = left_card
            .child(el().w_full().h(1.0).fill(t.border))
            .child(
                col()
                    .w_full()
                    .gap(9.0)
                    .child(
                        row()
                            .w_full()
                            .gap(12.0)
                            .center_y()
                            .child(icon_badge(
                                icon_lock(
                                    if any_kb_hw { t.accent } else { t.text_muted },
                                    16.0,
                                ),
                                any_kb_hw,
                                t,
                            ))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(1.0)
                                    .child(text("键盘硬件开关").font(FONT_CARD_TITLE).color(t.text))
                                    .child(
                                        text("EC 快捷键锁与键位切换")
                                            .font(FONT_CAPTION)
                                            .color(t.text_muted),
                                    ),
                            ),
                    )
                    .child(hw_keys),
            );
    }

    if s.battery_limit.supported {
        let mut bat_presets = row().w_full().gap(6.0).center_y();
        if s.battery_limit.enabled {
            bat_presets = bat_presets
                .child(pill_button("bat-start-dec", "起充-", false, t, |st| {
                    st.adjust_battery_start_pct(-10);
                }))
                .child(pill_button("bat-start-inc", "起充+", false, t, |st| {
                    st.adjust_battery_start_pct(10);
                }));
        }
        bat_presets = bat_presets
            .child(
                pill_button(
                    "bat-limit-off",
                    "100%",
                    !s.battery_limit.enabled,
                    t,
                    |st| st.set_battery_limit_preset(false, 95, 100),
                )
                .grow(1.0),
            )
            .child(
                pill_button(
                    "bat-limit-80",
                    "80%",
                    s.battery_limit.enabled && s.battery_limit.stop_pct == 80,
                    t,
                    |st| st.set_battery_limit_preset(true, 60, 80),
                )
                .grow(1.0),
            )
            .child(
                pill_button(
                    "bat-limit-90",
                    "90%",
                    s.battery_limit.enabled && s.battery_limit.stop_pct == 90,
                    t,
                    |st| st.set_battery_limit_preset(true, 70, 90),
                )
                .grow(1.0),
            );
        left_card = left_card
            .child(el().w_full().h(1.0).fill(t.border))
            .child(
                col()
                    .w_full()
                    .gap(9.0)
                    .child(
                        row()
                            .w_full()
                            .gap(12.0)
                            .center_y()
                            .child(icon_badge(
                                icon_battery(
                                    if s.battery_limit.enabled {
                                        t.accent
                                    } else {
                                        t.text_muted
                                    },
                                    16.0,
                                ),
                                s.battery_limit.enabled,
                                t,
                            ))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(1.0)
                                    .child(text("电池养护").font(FONT_CARD_TITLE).color(t.text))
                                    .child(
                                        text(if s.battery_limit.enabled {
                                            format!(
                                                "低于 {}% 起充 · 充至 {}% 停止",
                                                s.battery_limit.start_pct,
                                                s.battery_limit.stop_pct
                                            )
                                        } else {
                                            "允许充满 100%".to_string()
                                        })
                                        .font(FONT_CAPTION)
                                        .color(t.text_muted),
                                    ),
                            ),
                    )
                    .child(bat_presets),
            );
    }

    if s.gpu_mux.supported_mask != 0 {
        let mut mux_row = row().w_full().gap(6.0);
        for (bit, key, mode) in [
            (0, "mux-igpu", GpuMuxMode::IntegratedOnly),
            (1, "mux-dgpu", GpuMuxMode::DiscreteOnly),
            (2, "mux-hybrid", GpuMuxMode::MsHybrid),
            (3, "mux-dynamic", GpuMuxMode::Dynamic),
        ] {
            if (s.gpu_mux.supported_mask >> bit) & 1 != 0 {
                mux_row = mux_row.child(
                    pill_button(
                        key,
                        mode.label(),
                        s.gpu_mux.current == Some(mode),
                        t,
                        move |st| st.set_gpu_mux(mode),
                    )
                    .grow(1.0),
                );
            }
        }
        left_card = left_card
            .child(el().w_full().h(1.0).fill(t.border))
            .child(
                col()
                    .w_full()
                    .gap(9.0)
                    .child(
                        row()
                            .w_full()
                            .gap(12.0)
                            .center_y()
                            .child(icon_badge(icon_chip(t.accent, 16.0), true, t))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(1.0)
                                    .child(
                                        text("显卡输出 (MUX)")
                                            .font(FONT_CARD_TITLE)
                                            .color(t.text),
                                    )
                                    .child(
                                        text("切换后重启生效")
                                            .font(FONT_CAPTION)
                                            .color(t.text_muted),
                                    ),
                            ),
                    )
                    .child(mux_row),
            );
    }

    let mut hz_row = row().gap(6.0);
    for (idx, &hz) in s.available_refresh_rates.iter().take(4).enumerate() {
        let key: &'static str = match idx {
            0 => "hz-opt-0",
            1 => "hz-opt-1",
            2 => "hz-opt-2",
            _ => "hz-opt-3",
        };
        hz_row = hz_row.child(pill_button(
            key,
            &format!("{hz}Hz"),
            s.refresh_hz == hz,
            t,
            move |st| st.set_display_refresh_rate(hz),
        ));
    }

    let bl_row = row()
        .w_full()
        .gap(6.0)
        .child(
            pill_button("bl-off", "关闭", s.blue_light_level == 0, t, |st| {
                st.set_blue_light(0)
            })
            .grow(1.0),
        )
        .child(
            pill_button("bl-low", "轻度", s.blue_light_level == 1, t, |st| {
                st.set_blue_light(1)
            })
            .grow(1.0),
        )
        .child(
            pill_button("bl-mid", "中度", s.blue_light_level == 2, t, |st| {
                st.set_blue_light(2)
            })
            .grow(1.0),
        )
        .child(
            pill_button("bl-high", "高度", s.blue_light_level == 3, t, |st| {
                st.set_blue_light(3)
            })
            .grow(1.0),
        );

    let right_card = glass_card(t)
        .grow(48.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(13.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text("显示与硬件能力").font(FONT_MODE_TITLE).color(t.text))
                .child(el().grow(1.0))
                .child(
                    text(format!(
                        "{} · KB 0x{:02X}",
                        s.diagnostics.machine_label(),
                        s.capabilities.keyboard_type
                    ))
                    .font(FONT_MICRO)
                    .color(t.text_muted),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(icon_badge(icon_devices(t.accent, 16.0), true, t))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text("屏幕刷新率").font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            text(format!("当前 {} Hz", s.refresh_hz))
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                )
                .child(hz_row),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(9.0)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .child(icon_badge(
                            icon_sun(
                                if s.blue_light_level > 0 {
                                    t.accent
                                } else {
                                    t.text_muted
                                },
                                16.0,
                            ),
                            s.blue_light_level > 0,
                            t,
                        ))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(text("护眼蓝光滤镜").font(FONT_CARD_TITLE).color(t.text))
                                .child(
                                    text(if s.blue_light_level > 0 {
                                        "已减弱屏幕蓝光"
                                    } else {
                                        "标准色温"
                                    })
                                    .font(FONT_CAPTION)
                                    .color(t.text_muted),
                                ),
                        ),
                )
                .child(bl_row),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(text("硬件能力矩阵").font(FONT_CARD_TITLE).color(t.text))
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(cap_chip(
                            icon_sun(
                                if s.capabilities.has_keyboard_backlight {
                                    t.accent
                                } else {
                                    t.text_muted
                                },
                                13.0,
                            ),
                            "键盘背光",
                            s.capabilities.has_keyboard_backlight,
                            t,
                        ))
                        .child(cap_chip(
                            icon_sparkle(
                                if s.capabilities.supports_rgb_keyboard {
                                    t.accent
                                } else {
                                    t.text_muted
                                },
                                13.0,
                            ),
                            "RGB 光效",
                            s.capabilities.supports_rgb_keyboard,
                            t,
                        )),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(cap_chip(
                            icon_fan(
                                if s.capabilities.supports_fan_control {
                                    t.accent
                                } else {
                                    t.text_muted
                                },
                                13.0,
                            ),
                            "风扇控制",
                            s.capabilities.supports_fan_control,
                            t,
                        ))
                        .child(cap_chip(
                            icon_sliders(
                                if s.capabilities.supports_fan_offset {
                                    t.accent
                                } else {
                                    t.text_muted
                                },
                                13.0,
                            ),
                            "转速偏移",
                            s.capabilities.supports_fan_offset,
                            t,
                        )),
                ),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(if s.is_live_hardware {
                    t.success
                } else {
                    t.warning
                }))
                .child(
                    text(s.diagnostics.summary())
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap()
                        .font(FONT_CAPTION)
                        .color(if s.is_live_hardware {
                            t.text_muted
                        } else {
                            t.warning
                        }),
                )
                .child(
                    text(s.diagnostics.transport.badge_label())
                        .font(FONT_MONO_VAL)
                        .color(if s.is_live_hardware {
                            t.accent
                        } else {
                            t.warning
                        }),
                ),
        )
        .child(
            row()
                .w_full()
                .grow(1.0)
                .center_y()
                .child(power_cell_indicator(s.on_battery, s.battery_percent, t))
                .child(el().grow(1.0))
                .child(
                    col()
                        .gap(2.0)
                        .child(text("充电上限").font(FONT_CAPTION).color(t.text_muted))
                        .child(
                            text(if s.battery_limit.enabled {
                                format!(
                                    "{}% ~ {}%",
                                    s.battery_limit.start_pct, s.battery_limit.stop_pct
                                )
                            } else {
                                "100% 充满".to_string()
                            })
                            .font(FONT_MONO_VAL)
                            .color(t.text),
                        ),
                ),
        );

    row()
        .w_full()
        .h(492.0)
        .gap(16.0)
        .child(left_card)
        .child(right_card)
}


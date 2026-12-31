mod about;
mod components;
mod cooling;
mod devices;
mod lighting;
mod overview;
mod settings;

use about::about_view;
use cooling::cooling_view;
use devices::devices_view;
use lighting::lighting_view;
use overview::performance_view;
use settings::settings_view;
use crate::icons::{
    brand_badge, icon_anti_dust, icon_battery, icon_bolt, icon_chip, icon_command, icon_devices,
    icon_fan, icon_gauge, icon_info, icon_keyboard, icon_leaf, icon_lock, icon_palette, icon_power,
    icon_quiet, icon_shield, icon_sliders, icon_sparkle, icon_sun, icon_touchpad, icon_tray,
    icon_wind,
};
use crate::state::{AppState, Tab};
use crate::theme::{
    ACCENTS, AppTheme, FONT_BODY, FONT_CAPTION, FONT_CARD_TITLE, FONT_MICRO, FONT_MODE_TITLE,
    FONT_MONO_VAL,
};
use crate::widgets::{
    fan_offset_curve_section, keyboard_preview_deck, mini_ring_gauge, power_cell_indicator,
    rgb_to_linear_color, temp_trend_section, thermal_dial_gauge, turbine_fan_gauge,
};
use clevo_core::{FanMode, GpuMuxMode, PowerMode, RgbColor, RgbEffectMode};
use rune::tok::motion;
use rune::{
    Color, ColorScheme, Curve, Cx, Drag, Easing, El, Phase, ScrollSpec, Spring, Transition, col,
    effect, el, row, text,
};

// Exact spring physics ported from `bilalgursen/liquid-glass` (`engine.ts` / `physics.ts`).
#[inline]
pub(super) fn spring_drag() -> Spring {
    Spring::from_omega_zeta(40.0, 0.999)
}
#[inline]
pub(super) fn spring_slide() -> Spring {
    Spring::from_omega_zeta(14.0, 0.75)
}
#[inline]
pub(super) fn spring_press() -> Spring {
    Spring::from_omega_zeta(16.0, 0.60)
}
#[inline]
pub(super) fn spring_switch() -> Spring {
    Spring::from_omega_zeta(15.0, 0.70)
}
#[inline]
pub(super) fn spring_slider() -> Spring {
    Spring::from_omega_zeta(30.0, 1.0)
}

pub(super) fn thermal_tints(s: &AppState, t: AppTheme) -> (Color, Color, &'static str, &'static str) {
    let cpu_tint = if s.telemetry.cpu_temp_c >= 82 {
        t.danger
    } else if s.telemetry.cpu_temp_c >= 68 {
        t.warning
    } else {
        t.mode_eco
    };
    let gpu_tint = if !s.telemetry.is_gpu_active {
        t.text_muted
    } else if s.telemetry.gpu_temp_c >= 82 {
        t.danger
    } else if s.telemetry.gpu_temp_c >= 68 {
        t.warning
    } else {
        t.mode_eco
    };
    let cpu_status = if s.telemetry.cpu_temp_c >= 82 {
        "高温负载"
    } else if s.telemetry.cpu_temp_c >= 68 {
        "温度偏高"
    } else {
        "温控正常"
    };
    let gpu_status = if !s.telemetry.is_gpu_active {
        "节能休眠"
    } else if s.telemetry.gpu_temp_c >= 82 {
        "高温负载"
    } else if s.telemetry.gpu_temp_c >= 68 {
        "负载升温"
    } else {
        "独显活跃"
    };
    (cpu_tint, gpu_tint, cpu_status, gpu_status)
}

pub(super) fn power_mode_color(mode: PowerMode, t: AppTheme) -> Color {
    match mode {
        PowerMode::Quiet => t.mode_quiet,
        PowerMode::PowerSaving => t.mode_eco,
        PowerMode::Entertainment => t.mode_balance,
        PowerMode::Performance => t.mode_perf,
    }
}

pub fn root_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let glass = cx.window_backdrop().is_active();
    let t = AppTheme::build_glass(s.dark, s.accent_idx, glass, s.glass_transparency);
    cx.caption_color(t.text);

    let tab_key = match s.tab {
        Tab::Performance => "tab-performance",
        Tab::Cooling => "tab-cooling",
        Tab::Lighting => "tab-lighting",
        Tab::Devices => "tab-devices",
        Tab::Settings => "tab-settings",
        Tab::About => "tab-about",
    };

    let main_content = col()
        .key(tab_key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .scroll_margin(88.0)
        .motion_snaps()
        .transition(Transition::opacity())
        .transition_motion(
            Curve::tween(0.14, Easing::EASE_OUT),
            Curve::tween(0.10, Easing::EASE_IN),
        )
        .child(
            col()
                .w_full()
                .px(24.0)
                .pt(10.0)
                .pb(86.0)
                .gap(16.0)
                .child(match s.tab {
                    Tab::Performance => performance_view(s, t),
                    Tab::Cooling => cooling_view(s, t),
                    Tab::Lighting => lighting_view(s, t),
                    Tab::Devices => devices_view(s, t),
                    Tab::Settings => settings_view(s, t),
                    Tab::About => about_view(s, t),
                }),
        );

    col()
        .key("root")
        .w_full()
        .h_full()
        .gradient(t.bg, t.bg_bottom)
        .motion(Spring::smooth(0.42, 0.0))
        .child(top_navbar(s, t))
        .child(
            col()
                .key("main-pane")
                .grow(1.0)
                .w_full()
                .min_w(0.0)
                .min_h(0.0)
                .child(main_content)
                .children(s.status_message.as_ref().map(|msg| {
                    row()
                        .key("status-toast-layer")
                        .pin(Some(0.0), None, Some(0.0), Some(78.0))
                        .center()
                        .child(
                            row()
                                .key("status-toast")
                                .max_w(480.0)
                                .px(14.0)
                                .py(8.0)
                                .gap(8.0)
                                .center_y()
                                .radius(14.0)
                                .continuous_corners()
                                .gradient(t.glass_top, t.glass_bottom)
                                .border(1.0, t.accent.alpha(0.42))
                                .shadow(
                                    0.0,
                                    10.0,
                                    Color::BLACK.alpha(if t.dark { 0.36 } else { 0.10 }),
                                )
                                .transition(
                                    Transition::offset(0.0, 8.0)
                                        .combined(Transition::opacity()),
                                )
                                .transition_motion(
                                    Spring::smooth(0.26, 0.0),
                                    Curve::tween(0.14, Easing::EASE_OUT),
                                )
                                .child(el().size(6.0, 6.0).radius(3.0).fill(t.accent))
                                .child(
                                    text(msg.clone())
                                        .wrap()
                                        .font(FONT_CAPTION)
                                        .color(t.text),
                                ),
                        )
                }))
                .child(
                    row()
                        .key("floating-dock-layer")
                        .pin(Some(0.0), None, Some(0.0), Some(14.0))
                        .center()
                        .child(floating_nav_capsule(s, t)),
                ),
        )
}

fn top_navbar(s: &AppState, t: AppTheme) -> El {
    let badge_color = if s.is_live_hardware {
        t.success
    } else {
        t.warning
    };
    let badge_label = s.diagnostics.transport.badge_label();
    let (cpu_tint, gpu_tint, _, _) = thermal_tints(s, t);
    let gpu_short = if s.telemetry.is_gpu_active {
        format!("GPU {}°", s.telemetry.gpu_temp_c)
    } else {
        "GPU 休眠".to_string()
    };
    let mode_tint = power_mode_color(s.power_mode, t);

    let left_brand = row()
        .gap(8.0)
        .center_y()
        .child(brand_badge(20.0))
        .child(text("Clevo Control").font(FONT_CARD_TITLE).color(t.text))
        .child(
            row()
                .h(22.0)
                .px(8.0)
                .gap(5.0)
                .radius(11.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(badge_color))
                .child(text(badge_label).font(FONT_CAPTION).color(t.text_muted)),
        );

    let on_overview = s.tab == Tab::Performance;
    let mini_telemetry_pill = row()
        .key("topbar-telemetry-pill")
        .role("button")
        .label("实时硬件概览")
        .focusable(true)
        .no_window_drag()
        .h(26.0)
        .px(11.0)
        .gap(8.0)
        .radius(13.0)
        .fill(t.surface_elevated)
        .border(
            1.0,
            if on_overview {
                t.accent.alpha(0.36)
            } else {
                t.border
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.96)
        .motion(spring_press())
        .center_y()
        .on_press_tx(|st: &mut AppState, tx| {
            st.select_tab(Tab::Performance);
            st.nav_drag_x = None;
            tx.animated();
        })
        .child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(cpu_tint))
                .child(
                    text(format!("CPU {}°", s.telemetry.cpu_temp_c))
                        .font(FONT_MONO_VAL)
                        .color(t.text),
                ),
        )
        .child(el().size(1.0, 11.0).fill(t.border))
        .child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(gpu_tint))
                .child(text(gpu_short).font(FONT_MONO_VAL).color(t.text)),
        )
        .child(el().size(1.0, 11.0).fill(t.border))
        .child(
            text(s.power_mode.label())
                .font(FONT_MICRO)
                .color(mode_tint),
        );

    row()
        .w_full()
        .h(44.0)
        .px(18.0)
        .center_y()
        .motion(Spring::smooth(0.42, 0.0))
        .window_drag()
        .child(el().w(6.0))
        .child(left_brand)
        .child(el().grow(1.0).h_full().window_drag())
        .child(mini_telemetry_pill)
        .child(el().w(12.0).h_full().window_drag())
        // Reserve space for Windows 11 native caption buttons (- [] x)
        .child(el().w(136.0).h_full().window_drag())
}

fn floating_nav_capsule(s: &AppState, t: AppTheme) -> El {
    const TAB_W: f32 = 64.0;
    const TAB_GAP: f32 = 4.0;
    const PAD: f32 = 5.0;
    const TRACK_H: f32 = 54.0;
    const STEP: f32 = TAB_W + TAB_GAP;
    let tab_count = Tab::ALL.len();
    let max_idx = (tab_count - 1) as f32;
    let track_w = PAD * 2.0 + TAB_W * tab_count as f32 + TAB_GAP * max_idx;

    let active_idx = Tab::ALL.iter().position(|&tb| tb == s.tab).unwrap_or(0);
    let dragging = s.nav_drag_x.is_some();
    let base_slider_x = s.nav_drag_x.unwrap_or(PAD + active_idx as f32 * STEP);
    let preview_idx = ((base_slider_x - PAD + STEP * 0.5) / STEP)
        .floor()
        .clamp(0.0, max_idx) as usize;
    let visual_tab = if dragging {
        Tab::ALL[preview_idx]
    } else {
        s.tab
    };
    let slider_x = if dragging {
        base_slider_x - 4.0
    } else {
        base_slider_x
    };
    let slider_y = if dragging { 0.0 } else { 5.0 };
    let slider_w = if dragging { TAB_W + 8.0 } else { TAB_W };
    let slider_h = if dragging { 54.0 } else { 44.0 };
    let nav_progress = ((base_slider_x - PAD) / (max_idx * STEP)).clamp(0.0, 1.0);

    let nav_shell = effect(crate::glass_fx::MARK_NAV_SHELL)
        .key("nav-shell")
        .paint_order(0)
        .effect_backdrop(true)
        .effect_bleed(22.0)
        .effect_data([0.0, nav_progress, 0.0, 0.0])
        .absolute(0.0, 0.0)
        .size(track_w, TRACK_H)
        .radius(TRACK_H * 0.5);

    let slider = effect(crate::glass_fx::MARK_NAV_LENS)
        .key("nav-slider")
        .paint_order(if dragging { 3 } else { 1 })
        .effect_backdrop(true)
        .effect_bleed(26.0)
        .effect_data([if dragging { 1.0 } else { 0.0 }, nav_progress, 0.0, 0.0])
        .absolute(slider_x, slider_y)
        .size(slider_w, slider_h)
        .radius(slider_h * 0.5)
        .animated_changes()
        .motion(if dragging {
            spring_drag()
        } else {
            spring_slide()
        });

    let mut labels_row = row()
        .key("nav-labels")
        .paint_order(2)
        .w_full()
        .h_full()
        .padding(PAD)
        .gap(TAB_GAP)
        .center_y();

    for (tab_idx, tab) in Tab::ALL.into_iter().enumerate() {
        let active = visual_tab == tab;
        let fg = if active { t.accent } else { t.text_muted };
        let (short_label, icon) = match tab {
            Tab::Performance => ("概览", icon_gauge(fg, 17.0)),
            Tab::Cooling => ("散热", icon_fan(fg, 17.0)),
            Tab::Lighting => ("灯效", icon_sparkle(fg, 17.0)),
            Tab::Devices => ("设备", icon_devices(fg, 17.0)),
            Tab::Settings => ("设置", icon_sliders(fg, 17.0)),
            Tab::About => ("关于", icon_info(fg, 17.0)),
        };
        labels_row = labels_row.child(
            col()
                .key(tab.key())
                .role("button")
                .label(tab.label())
                .focusable(true)
                .w(TAB_W)
                .h(44.0)
                .gap(2.0)
                .center()
                .radius(22.0)
                .hover(t.hover_tint)
                .press_scale(0.95)
                .motion(spring_press())
                .on_press_tx(move |st: &mut AppState, tx| {
                    st.select_tab(tab);
                    st.nav_drag_x = None;
                    tx.animated();
                })
                .on_drag(move |st: &mut AppState, d: &mut Drag, tx| {
                    let max_x = PAD + max_idx * STEP;
                    let base_x = PAD + tab_idx as f32 * STEP;
                    match d.phase {
                        Phase::Down => {}
                        Phase::Move => {
                            if d.dx.abs() > 5.0 {
                                let sx = (base_x + d.dx).clamp(PAD - 4.0, max_x + 4.0);
                                st.nav_drag_x = Some(sx);
                            }
                        }
                        Phase::Up => {
                            if !d.cancelled()
                                && let Some(sx) = st.nav_drag_x
                            {
                                let idx = ((sx - PAD + STEP * 0.5) / STEP)
                                    .floor()
                                    .clamp(0.0, max_idx) as usize;
                                st.select_tab(Tab::ALL[idx]);
                            }
                            st.nav_drag_x = None;
                            tx.animated();
                        }
                    }
                })
                .child(
                    el().scale(if active { 1.06 } else { 1.0 })
                        .motion(spring_press())
                        .child(icon),
                )
                .child(
                    text(short_label)
                        .font(FONT_MICRO)
                        .color(if active { t.text } else { t.text_muted }),
                ),
        );
    }

    el().key("nav-track")
        .size(track_w, TRACK_H)
        .radius(TRACK_H * 0.5)
        .continuous_corners()
        .border_gradient(
            1.0,
            Color::WHITE.alpha(if t.dark { 0.14 } else { 0.55 }),
            Color::WHITE.alpha(if t.dark { 0.04 } else { 0.22 }),
        )
        .shadow(
            0.0,
            14.0,
            Color::BLACK.alpha(if t.dark { 0.48 } else { 0.10 }),
        )
        .motion(Spring::smooth(0.42, 0.0))
        .child(nav_shell)
        .child(slider)
        .child(labels_row)
}

#[derive(Clone, Copy)]
pub(super) struct ModeSlot<M: Copy> {
    pub(super) mode: M,
    pub(super) key: &'static str,
    pub(super) label: &'static str,
    pub(super) tint_id: f32,
    pub(super) tint_color: Color,
    pub(super) icon_fn: fn(Color, f32) -> El,
}

/// Sleek 44px full-pill (`radius = 22.0`) Liquid Glass segmented bar with smooth drag-to-slide
/// and crystal-droplet lens swell over passing labels (`MARK_MODE_LENS`).
#[allow(clippy::too_many_arguments)]
pub(super) fn segmented_mode_bar<M: Copy + PartialEq + 'static>(
    bar_key: &'static str,
    layer_key: &'static str,
    spacer_key: &'static str,
    lens_key: &'static str,
    modes: Vec<ModeSlot<M>>,
    current: M,
    drag_frac: Option<f32>,
    t: AppTheme,
    get_drag: fn(&AppState) -> Option<f32>,
    set_drag: fn(&mut AppState, Option<f32>),
    set_mode: fn(&mut AppState, M),
    get_mode: fn(&AppState) -> M,
) -> El {
    let count = modes.len().max(1);
    let slot_frac = 1.0 / count as f32;
    let max_offset = (1.0 - slot_frac).max(0.0);
    let max_idx = (count - 1) as f32;
    let bar_w: f32 = if count <= 3 { 286.0 } else { 368.0 };
    const BAR_H: f32 = 44.0;

    let active_idx = modes
        .iter()
        .position(|slot| slot.mode == current)
        .unwrap_or(0);
    let dragging = drag_frac.is_some();
    let offset_frac = drag_frac
        .unwrap_or(active_idx as f32 * slot_frac)
        .clamp(0.0, max_offset);
    let progress = if max_offset > 0.0 {
        (offset_frac / max_offset).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let live_idx = ((offset_frac + slot_frac * 0.5) / slot_frac)
        .floor()
        .clamp(0.0, max_idx) as usize;
    let active_tint_id = modes[live_idx].tint_id;

    let lens_w_frac = if dragging {
        (slot_frac + 0.02).min(1.0)
    } else {
        slot_frac
    };
    let spacer_frac = if dragging {
        (offset_frac - 0.01).clamp(0.0, (1.0 - lens_w_frac).max(0.0))
    } else {
        offset_frac
    };

    let mode_values: Vec<M> = modes.iter().map(|s| s.mode).collect();

    let mode_lens_layer = row()
        .key(layer_key)
        .paint_order(if dragging { 3 } else { 1 })
        .absolute(0.0, if dragging { -1.0 } else { 4.0 })
        .w_full()
        .h(if dragging { 46.0 } else { 36.0 })
        .px(4.0)
        .animated_changes()
        .motion(if dragging {
            spring_press()
        } else {
            spring_slide()
        })
        .child(
            el().key(spacer_key)
                .w_frac(spacer_frac)
                .h_full()
                .animated_changes()
                .motion(if dragging {
                    spring_drag()
                } else {
                    spring_slide()
                }),
        )
        .child(
            el().w_frac(lens_w_frac).h_full().child(
                effect(crate::glass_fx::MARK_MODE_LENS)
                    .key(lens_key)
                    .effect_backdrop(true)
                    .effect_bleed(22.0)
                    .effect_data([
                        if dragging { 1.0 } else { 0.0 },
                        progress,
                        active_tint_id,
                        0.0,
                    ])
                    .w_full()
                    .h_full()
                    .radius(if dragging { 23.0 } else { 18.0 })
                    .animated_changes()
                    .motion(if dragging {
                        spring_press()
                    } else {
                        spring_slide()
                    }),
            ),
        );

    let mut buttons_row = row()
        .paint_order(2)
        .w_full()
        .h_full()
        .padding(4.0)
        .center_y();

    let visual_mode = if dragging {
        modes[live_idx].mode
    } else {
        current
    };

    for (btn_idx, slot) in modes.into_iter().enumerate() {
        let active = visual_mode == slot.mode;
        let icon_color = if active {
            slot.tint_color
        } else {
            t.text_muted
        };
        let icon_el = (slot.icon_fn)(icon_color, 14.5);
        let drag_modes = mode_values.clone();

        buttons_row = buttons_row.child(
            row()
                .key(slot.key)
                .role("button")
                .label(slot.label)
                .focusable(true)
                .w_frac(slot_frac)
                .h_full()
                .gap(6.0)
                .center()
                .radius(18.0)
                .hover(t.hover_tint)
                .press_scale(0.96)
                .motion(spring_press())
                .on_press_tx(move |st: &mut AppState, tx| {
                    set_drag(st, None);
                    set_mode(st, slot.mode);
                    tx.animated();
                })
                .on_drag(move |st: &mut AppState, d: &mut Drag, tx| match d.phase {
                    Phase::Down => {}
                    Phase::Move => {
                        if d.dx.abs() > 4.0 {
                            let slot_w = d.w.max(1.0);
                            let frac = (btn_idx as f32 * slot_frac + (d.dx / slot_w) * slot_frac)
                                .clamp(0.0, max_offset);
                            set_drag(st, Some(frac));
                        }
                    }
                    Phase::Up => {
                        if !d.cancelled()
                            && let Some(frac) = get_drag(st)
                        {
                            let idx = ((frac + slot_frac * 0.5) / slot_frac)
                                .floor()
                                .clamp(0.0, max_idx) as usize;
                            let target = drag_modes[idx];
                            if get_mode(st) != target {
                                set_mode(st, target);
                            }
                        }
                        set_drag(st, None);
                        tx.animated();
                    }
                })
                .child(
                    el().scale(if active { 1.07 } else { 1.0 })
                        .motion(spring_press())
                        .child(icon_el),
                )
                .child(
                    text(slot.label)
                        .font(if active { FONT_CARD_TITLE } else { FONT_BODY })
                        .color(if active { t.text } else { t.text_muted }),
                ),
        );
    }

    el().key(bar_key)
        .size(bar_w, BAR_H)
        .radius(BAR_H * 0.5)
        .fill(t.surface_alt)
        .border(1.0, t.border)
        .motion(Spring::smooth(0.42, 0.0))
        .child(mode_lens_layer)
        .child(buttons_row)
}


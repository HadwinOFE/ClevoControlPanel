use super::*;
pub(super) fn glass_card(t: AppTheme) -> El {
    col()
        .w_full()
        .radius(20.0)
        .continuous_corners()
        .gradient(t.glass_top, t.glass_bottom)
        .border_gradient(1.0, t.rim_top, t.rim_bottom)
        .shadow(
            0.0,
            10.0,
            Color::BLACK.alpha(if t.dark { 0.24 } else { 0.055 }),
        )
        .motion(Spring::smooth(0.42, 0.0))
}

pub(super) fn icon_badge(icon: El, active: bool, t: AppTheme) -> El {
    el().size(32.0, 32.0)
        .radius(9.0)
        .fill(if active {
            t.accent_soft
        } else {
            t.surface_alt
        })
        .center()
        .child(icon)
}

pub(super) fn cap_chip(icon: El, label: &str, supported: bool, t: AppTheme) -> El {
    row()
        .grow(1.0)
        .px(10.0)
        .py(8.0)
        .gap(6.0)
        .radius(10.0)
        .center_y()
        .fill(if supported {
            t.accent_soft
        } else {
            t.surface_alt
        })
        .border(
            1.0,
            if supported {
                t.accent.alpha(0.32)
            } else {
                t.border
            },
        )
        .child(icon)
        .child(
            text(label)
                .font(FONT_CAPTION)
                .color(if supported { t.accent } else { t.text_muted }),
        )
}

pub(super) fn pill_button(
    key: &'static str,
    label: &str,
    active: bool,
    t: AppTheme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .min_w(30.0)
        .center()
        .px(10.0)
        .py(5.5)
        .radius(9.0)
        .continuous_corners()
        .gradient(
            if active {
                if t.dark {
                    t.accent.alpha(0.28)
                } else {
                    t.accent_soft
                }
            } else {
                t.glass_top
            },
            if active {
                if t.dark {
                    t.accent.alpha(0.14)
                } else {
                    t.accent.alpha(0.08)
                }
            } else {
                t.surface_alt
            },
        )
        .border_gradient(
            1.0,
            if active { t.accent.alpha(0.75) } else { t.rim_top },
            if active { t.accent.alpha(0.45) } else { t.rim_bottom },
        )
        .shadow(
            0.0,
            if active { 4.0 } else { 2.0 },
            if active {
                t.accent.alpha(0.18)
            } else {
                Color::BLACK.alpha(if t.dark { 0.16 } else { 0.04 })
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.95)
        .motion(spring_press())
        .on_press(on_press)
        .child(
            text(label)
                .font(if active { FONT_MONO_VAL } else { FONT_CAPTION })
                .color(if active { t.accent } else { t.text }),
        )
}

/// Reusable Liquid Glass draggable slider (ported from `bilalgursen/liquid-glass` `RangeSlider.tsx`).
/// Click anywhere on the track to jump, drag smoothly with swollen crystal lens refraction.
pub(super) fn glass_slider(
    key: &'static str,
    label: &'static str,
    ratio: f32,
    tint: Color,
    s: &AppState,
    t: AppTheme,
    on_change: impl Fn(&mut AppState, f32, bool) + 'static,
) -> El {
    const HIT_H: f32 = 28.0;
    const TRACK_H: f32 = 7.0;
    const KNOB_REST_W: f32 = 24.0;
    const KNOB_REST_H: f32 = 15.0;
    const KNOB_DRAG_W: f32 = 34.0;
    const KNOB_DRAG_H: f32 = 21.0;

    let ratio = ratio.clamp(0.0, 1.0);
    let dragging = s.active_slider_key == Some(key);
    let knob_w = if dragging { KNOB_DRAG_W } else { KNOB_REST_W };
    let knob_h = if dragging { KNOB_DRAG_H } else { KNOB_REST_H };
    let knob_y = (HIT_H - knob_h) * 0.5;
    let track_y = (HIT_H - TRACK_H) * 0.5;

    let knob = effect(crate::glass_fx::MARK_SLIDER_KNOB)
        .key(format!("{key}-knob"))
        .effect_backdrop(true)
        .effect_bleed(16.0)
        .effect_data([if dragging { 1.0 } else { 0.0 }, ratio, 0.0, 0.0])
        .size(knob_w, knob_h)
        .radius(knob_h * 0.5)
        .animated_changes()
        .motion(if dragging {
            spring_drag()
        } else {
            spring_press()
        });

    el().key(key)
        .role("slider")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .min_w(90.0)
        .h(HIT_H)
        .on_drag(move |st: &mut AppState, d: &mut Drag, tx| {
            let span = (d.w - KNOB_REST_W).max(1.0);
            let ratio_at = |x: f32| ((x - KNOB_REST_W * 0.5) / span).clamp(0.0, 1.0);
            match d.phase {
                Phase::Down => {
                    d.data = ratio;
                    st.active_slider_key = Some(key);
                    on_change(st, ratio_at(d.x), false);
                    tx.animated();
                }
                Phase::Move => {
                    st.active_slider_key = Some(key);
                    on_change(st, ratio_at(d.x), false);
                }
                Phase::Up => {
                    st.active_slider_key = None;
                    if d.cancelled() {
                        on_change(st, d.data, true);
                    } else {
                        on_change(st, ratio_at(d.x), true);
                    }
                    tx.animated();
                }
            }
        })
        .child(
            el().absolute(0.0, track_y)
                .w_full()
                .h(TRACK_H)
                .radius(TRACK_H * 0.5)
                .fill(t.surface_alt)
                .border(1.0, t.border),
        )
        .child(
            el().key(format!("{key}-fill"))
                .absolute(0.0, track_y)
                .w_frac(ratio)
                .min_w(if ratio > 0.005 { TRACK_H } else { 0.0 })
                .h(TRACK_H)
                .radius(TRACK_H * 0.5)
                .fill(tint)
                .animated_changes()
                .motion(if dragging {
                    spring_drag()
                } else {
                    spring_slider()
                }),
        )
        .child(
            row()
                .absolute(0.0, knob_y)
                .w_full()
                .h(knob_h)
                .center_y()
                .child(
                    el().key(format!("{key}-sp"))
                        .grow(ratio)
                        .min_w(0.0)
                        .h(1.0)
                        .animated_changes()
                        .motion(if dragging {
                            spring_drag()
                        } else {
                            spring_slider()
                        }),
                )
                .child(knob)
                .child(el().grow(1.0 - ratio).min_w(0.0).h(1.0)),
        )
}

/// Liquid Glass toggle switch (ported from `bilalgursen/liquid-glass` `Switch.tsx`).
/// Supports both click-to-toggle and smooth drag-to-slide with swollen crystal droplet optics.
pub(super) fn switch_control(
    key: &'static str,
    label: &'static str,
    checked: bool,
    s: &AppState,
    t: AppTheme,
    on_set: impl Fn(&mut AppState, bool) + Copy + 'static,
) -> El {
    const TRACK_W: f32 = 48.0;
    const TRACK_H: f32 = 24.0;
    const REST_W: f32 = 28.0;
    const REST_H: f32 = 18.0;
    const DRAG_W: f32 = 36.0;
    const DRAG_H: f32 = 26.0;
    const TRAVEL: f32 = TRACK_W - REST_W - 6.0; // 14.0pt

    let dragging = s.active_switch_key == Some(key);
    let live_frac = if dragging {
        s.switch_drag_frac
            .unwrap_or(if checked { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0)
    } else if checked {
        1.0
    } else {
        0.0
    };
    let visually_on = live_frac >= 0.5;

    let knob_w = if dragging { DRAG_W } else { REST_W };
    let knob_h = if dragging { DRAG_H } else { REST_H };
    let knob_x = if dragging {
        -1.0 + live_frac * TRAVEL
    } else {
        3.0 + live_frac * TRAVEL
    };
    let knob_y = (TRACK_H - knob_h) * 0.5;

    let knob = effect(crate::glass_fx::MARK_SWITCH_KNOB)
        .key(format!("{key}-knob"))
        .effect_backdrop(true)
        .effect_bleed(16.0)
        .effect_data([if dragging { 1.0 } else { 0.0 }, live_frac, 0.0, 0.0])
        .size(knob_w, knob_h)
        .radius(knob_h * 0.5)
        .animated_changes()
        .motion(if dragging {
            spring_drag()
        } else {
            spring_switch()
        })
        .absolute(knob_x, knob_y);

    el().key(key)
        .role("switch")
        .label(label)
        .checked(checked)
        .focusable(true)
        .size(TRACK_W, TRACK_H)
        .radius(TRACK_H * 0.5)
        .continuous_corners()
        .gradient(
            if visually_on { t.accent } else { t.surface_alt },
            if visually_on {
                t.accent.alpha(0.84)
            } else {
                t.glass_bottom
            },
        )
        .border_gradient(
            1.0,
            if visually_on {
                t.accent.alpha(0.92)
            } else {
                t.rim_top
            },
            if visually_on {
                t.accent.alpha(0.55)
            } else {
                t.rim_bottom
            },
        )
        .shadow(
            0.0,
            if visually_on { 5.0 } else { 2.0 },
            if visually_on {
                t.accent.alpha(0.24)
            } else {
                Color::BLACK.alpha(if t.dark { 0.18 } else { 0.05 })
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.95)
        .motion(spring_switch())
        .on_press_tx(move |st: &mut AppState, tx| {
            st.active_switch_key = None;
            st.switch_drag_frac = None;
            on_set(st, !checked);
            tx.animated();
        })
        .on_drag(move |st: &mut AppState, d: &mut Drag, tx| match d.phase {
            Phase::Down => {
                d.data = if checked { 1.0 } else { 0.0 };
            }
            Phase::Move => {
                if d.dx.abs() > 3.0 {
                    let frac = (d.data + d.dx / 20.0).clamp(0.0, 1.0);
                    st.active_switch_key = Some(key);
                    st.switch_drag_frac = Some(frac);
                }
            }
            Phase::Up => {
                if !d.cancelled() && st.active_switch_key == Some(key) {
                    let target = st.switch_drag_frac.unwrap_or(d.data) >= 0.5;
                    on_set(st, target);
                }
                st.active_switch_key = None;
                st.switch_drag_frac = None;
                tx.animated();
            }
        })
        .child(knob)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn fan_anim_segmented(
    track_key: &'static str,
    dyn_key: &'static str,
    stat_key: &'static str,
    btn_w: f32,
    btn_h: f32,
    pad: f32,
    gap: f32,
    track_h: f32,
    track_radius: f32,
    btn_radius: f32,
    font_active: rune::tok::TextStyle,
    font_idle: rune::tok::TextStyle,
    s: &AppState,
    t: AppTheme,
) -> El {
    let step = btn_w + gap;
    let track_w = pad * 2.0 + btn_w * 2.0 + gap;

    let dragging = s.fan_anim_drag_key == Some(track_key);
    let active_idx = if s.fan_animation { 0.0 } else { 1.0 };
    let base_x = if dragging {
        s.fan_anim_drag_x.unwrap_or(pad + active_idx * step)
    } else {
        pad + active_idx * step
    };

    let sl_x = if dragging { base_x - 3.0 } else { base_x };
    let sl_y = if dragging {
        (track_h - (btn_h + 6.0)) * 0.5
    } else {
        pad
    };
    let sl_w = if dragging { btn_w + 6.0 } else { btn_w };
    let sl_h = if dragging { btn_h + 6.0 } else { btn_h };
    let progress = ((base_x - pad) / step).clamp(0.0, 1.0);

    let slider = effect(crate::glass_fx::MARK_THEME_LENS)
        .key(format!("{track_key}-slider"))
        .paint_order(if dragging { 3 } else { 1 })
        .effect_backdrop(true)
        .effect_bleed(14.0)
        .effect_data([if dragging { 1.0 } else { 0.0 }, progress, 0.0, 0.0])
        .absolute(sl_x, sl_y)
        .size(sl_w, sl_h)
        .radius(if dragging {
            btn_radius + 2.0
        } else {
            btn_radius
        })
        .animated_changes()
        .motion(if dragging {
            spring_drag()
        } else {
            spring_slide()
        });

    let visual_dynamic = if dragging {
        base_x < pad + step * 0.5
    } else {
        s.fan_animation
    };

    let make_btn = |is_dynamic: bool, key: &'static str, lbl: &'static str| {
        let idx = if is_dynamic { 0.0 } else { 1.0 };
        let selected = visual_dynamic == is_dynamic;
        row()
            .key(key)
            .role("button")
            .label(lbl)
            .focusable(true)
            .w(btn_w)
            .h(btn_h)
            .center()
            .radius(btn_radius)
            .hover(t.hover_tint)
            .motion(spring_press())
            .on_press_tx(move |st: &mut AppState, tx| {
                st.fan_anim_drag_key = None;
                st.fan_anim_drag_x = None;
                st.set_fan_animation(is_dynamic);
                tx.animated();
            })
            .on_drag(move |st: &mut AppState, d: &mut Drag, tx| {
                let max_x = pad + step;
                let origin_x = pad + idx * step;
                match d.phase {
                    Phase::Down => {}
                    Phase::Move => {
                        if d.dx.abs() > 3.0 {
                            let sx = (origin_x + d.dx).clamp(pad, max_x);
                            st.fan_anim_drag_key = Some(track_key);
                            st.fan_anim_drag_x = Some(sx);
                        }
                    }
                    Phase::Up => {
                        if !d.cancelled()
                            && st.fan_anim_drag_key == Some(track_key)
                            && let Some(sx) = st.fan_anim_drag_x
                        {
                            let target_dynamic = sx < pad + step * 0.5;
                            st.set_fan_animation(target_dynamic);
                        }
                        st.fan_anim_drag_key = None;
                        st.fan_anim_drag_x = None;
                        tx.animated();
                    }
                }
            })
            .child(
                text(lbl)
                    .font(if selected { font_active } else { font_idle })
                    .color(if selected {
                        if is_dynamic { t.accent } else { t.text }
                    } else {
                        t.text_muted
                    }),
            )
    };

    let btns = row()
        .paint_order(2)
        .w_full()
        .h_full()
        .padding(pad)
        .gap(gap)
        .center_y()
        .child(make_btn(true, dyn_key, "动态"))
        .child(make_btn(false, stat_key, "静态"));

    el().key(track_key)
        .size(track_w, track_h)
        .radius(track_radius)
        .continuous_corners()
        .fill(t.surface_alt)
        .border(1.0, t.border)
        .motion(Spring::smooth(0.42, 0.0))
        .child(slider)
        .child(btns)
}

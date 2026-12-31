use super::components::*;
use super::*;

const REPO_URL: &str = "https://github.com/xukuncai-hub/ClevoControlPanel";
const RELEASES_URL: &str = "https://github.com/xukuncai-hub/ClevoControlPanel/releases";
const ISSUES_URL: &str = "https://github.com/xukuncai-hub/ClevoControlPanel/issues";
const PR2_URL: &str = "https://github.com/xukuncai-hub/ClevoControlPanel/pull/2";
const FORK_SEAN_URL: &str = "https://github.com/SeanLiu1995/ClevoControlPanel";
const RUNE_URL: &str = "https://github.com/anomalyco/rune";
const LIQUID_GLASS_URL: &str = "https://github.com/bilalgursen/liquid-glass";
const QQ_GROUP: &str = "1092104015";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn open_external_url(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd.exe")
            .args(["/c", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("无法打开浏览器：{e}"))
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err("当前平台暂不支持打开外部链接".into())
    }
}

fn info_kv_row(label: &str, value: &str, t: AppTheme) -> El {
    row()
        .w_full()
        .py(3.5)
        .center_y()
        .child(text(label).font(FONT_CAPTION).color(t.text_muted))
        .child(el().grow(1.0))
        .child(text(value).font(FONT_MONO_VAL).color(t.text))
}

fn model_chip(label: &str, t: AppTheme) -> El {
    row()
        .px(9.0)
        .py(4.0)
        .radius(8.0)
        .fill(t.surface_alt)
        .border(1.0, t.border)
        .child(text(label).font(FONT_MICRO).color(t.text))
}

fn action_btn(
    key: &'static str,
    label: &str,
    primary: bool,
    t: AppTheme,
    url: &'static str,
    toast: &'static str,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .h(34.0)
        .center()
        .radius(11.0)
        .continuous_corners()
        .fill(if primary {
            t.accent_soft
        } else {
            t.surface_alt
        })
        .border(
            1.0,
            if primary {
                t.accent.alpha(0.32)
            } else {
                t.border
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.96)
        .motion(spring_press())
        .on_press(move |st: &mut AppState| match open_external_url(url) {
            Ok(()) => st.set_status_toast(toast),
            Err(err) => st.set_status_toast(err),
        })
        .child(
            text(label)
                .font(if primary { FONT_CARD_TITLE } else { FONT_BODY })
                .color(if primary { t.accent } else { t.text }),
        )
}

#[allow(clippy::too_many_arguments)]
fn contributor_row(
    key: &'static str,
    badge_char: &str,
    name: &str,
    role: &str,
    detail: &str,
    accent: bool,
    url: &'static str,
    toast: &'static str,
    t: AppTheme,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(true)
        .w_full()
        .px(11.0)
        .py(8.5)
        .gap(11.0)
        .center_y()
        .radius(12.0)
        .continuous_corners()
        .fill(if accent { t.accent_soft } else { t.surface_alt })
        .border(
            1.0,
            if accent {
                t.accent.alpha(0.28)
            } else {
                t.border
            },
        )
        .hover(t.hover_tint)
        .press_scale(0.985)
        .motion(spring_press())
        .on_press(move |st: &mut AppState| match open_external_url(url) {
            Ok(()) => st.set_status_toast(toast),
            Err(err) => st.set_status_toast(err),
        })
        .child(
            row()
                .size(34.0, 34.0)
                .radius(11.0)
                .center()
                .fill(if accent { t.accent } else { t.surface })
                .border(1.0, if accent { t.accent } else { t.border })
                .child(
                    text(badge_char)
                        .font(FONT_CARD_TITLE)
                        .color(if accent { Color::WHITE } else { t.text }),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    row()
                        .gap(7.0)
                        .center_y()
                        .child(text(name).font(FONT_CARD_TITLE).color(t.text))
                        .child(
                            row()
                                .px(6.0)
                                .py(1.5)
                                .radius(6.0)
                                .fill(t.surface)
                                .border(1.0, t.border)
                                .child(
                                    text(role)
                                        .font(FONT_MICRO)
                                        .color(if accent { t.accent } else { t.text_muted }),
                                ),
                        ),
                )
                .child(
                    text(detail)
                        .w_full()
                        .wrap()
                        .font(FONT_CAPTION)
                        .color(t.text_muted),
                ),
        )
}

fn credit_row(
    key: &'static str,
    name: &str,
    desc: &str,
    url: &'static str,
    toast: &'static str,
    t: AppTheme,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(true)
        .w_full()
        .px(10.0)
        .py(7.0)
        .gap(9.0)
        .center_y()
        .radius(10.0)
        .fill(t.surface_alt)
        .border(1.0, t.border)
        .hover(t.hover_tint)
        .press_scale(0.985)
        .motion(spring_press())
        .on_press(move |st: &mut AppState| match open_external_url(url) {
            Ok(()) => st.set_status_toast(toast),
            Err(err) => st.set_status_toast(err),
        })
        .child(
            row()
                .px(7.0)
                .py(2.0)
                .radius(6.0)
                .fill(t.surface)
                .border(1.0, t.border)
                .child(text(name).font(FONT_MICRO).color(t.text)),
        )
        .child(
            text(desc)
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(FONT_CAPTION)
                .color(t.text_muted),
        )
}

/// "关于" page: balanced dual-card layout with version info, verified models, repo actions,
/// clickable contributors, open-source credits, and properly wrapped disclaimer footer.
pub(super) fn about_view(s: &AppState, t: AppTheme) -> El {
    let version_badge = format!("v{APP_VERSION}");

    let left_card = glass_card(t)
        .grow(48.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(brand_badge(40.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    text("Clevo Control Panel")
                                        .font(FONT_MODE_TITLE)
                                        .color(t.text),
                                )
                                .child(
                                    row()
                                        .px(8.0)
                                        .py(2.0)
                                        .radius(8.0)
                                        .fill(t.accent_soft)
                                        .border(1.0, t.accent.alpha(0.30))
                                        .child(
                                            text(version_badge)
                                                .font(FONT_MONO_VAL)
                                                .color(t.accent),
                                        ),
                                ),
                        )
                        .child(
                            text("轻量级蓝天（Clevo）模具硬件控制面板")
                                .font(FONT_CAPTION)
                                .color(t.text_muted),
                        ),
                ),
        )
        .child(
            text("基于 Rust 2024 与 Rune GPU 液态玻璃构建，直接通过 InsydeDCHU / ACPI / WMI 控制性能模式、风扇曲线、键盘灯效、电池养护与显卡 MUX。")
                .w_full()
                .wrap()
                .font(FONT_BODY)
                .color(t.text_muted),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(1.0)
                .child(info_kv_row("开源协议", "MIT License", t))
                .child(info_kv_row(
                    "连接通道",
                    s.diagnostics.transport.badge_label(),
                    t,
                ))
                .child(info_kv_row("技术栈", "Rust · Rune · wgpu", t))
                .child(info_kv_row("交流 QQ 群", QQ_GROUP, t))
                .child(info_kv_row("GitHub 仓库", "xukuncai-hub/ClevoControlPanel", t)),
        )
        .child(el().w_full().h(1.0).fill(t.border))
        .child(
            col()
                .w_full()
                .gap(7.0)
                .child(text("已实机验证机型").font(FONT_CAPTION).color(t.text_muted))
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .center_y()
                        .child(model_chip("隐星 P15 24H", t))
                        .child(model_chip("将星 X15 AT 23", t))
                        .child(model_chip("MEOW R16 24H", t)),
                ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(action_btn(
                    "about-open-repo",
                    "GitHub 仓库",
                    true,
                    t,
                    REPO_URL,
                    "已在浏览器打开 GitHub 仓库",
                ))
                .child(action_btn(
                    "about-open-releases",
                    "版本发布",
                    false,
                    t,
                    RELEASES_URL,
                    "已在浏览器打开 Releases 页面",
                ))
                .child(action_btn(
                    "about-open-issues",
                    "反馈问题",
                    false,
                    t,
                    ISSUES_URL,
                    "已在浏览器打开 Issues 页面",
                )),
        );

    let right_card = glass_card(t)
        .grow(52.0)
        .min_w(0.0)
        .h_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("贡献者与致谢").font(FONT_MODE_TITLE).color(t.text))
                .child(el().grow(1.0))
                .child(
                    row()
                        .px(8.0)
                        .py(3.0)
                        .radius(8.0)
                        .fill(t.surface_alt)
                        .border(1.0, t.border)
                        .child(text("点击可访问主页").font(FONT_MICRO).color(t.text_muted)),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(7.0)
                .child(contributor_row(
                    "about-contrib-author",
                    "X",
                    "xukuncai",
                    "作者 / 维护者",
                    "项目架构、GPU 液态玻璃界面与核心协议适配",
                    true,
                    REPO_URL,
                    "已在浏览器打开作者仓库",
                    t,
                ))
                .child(contributor_row(
                    "about-contrib-hadwin",
                    "H",
                    "HadwinOFE",
                    "代码贡献者",
                    "PR #2 · 适配 MEOW R16 24H、DSDT 探测与启动恢复",
                    false,
                    PR2_URL,
                    "已在浏览器打开 PR #2",
                    t,
                ))
                .child(contributor_row(
                    "about-contrib-sean",
                    "S",
                    "SeanLiu1995",
                    "社区分支",
                    "Fork 适配神舟战神 G7-CT7NA · 社区维护版",
                    false,
                    FORK_SEAN_URL,
                    "已在浏览器打开社区 Fork 分支",
                    t,
                )),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(text("开源致谢").font(FONT_CARD_TITLE).color(t.text))
                .child(credit_row(
                    "about-credit-rune",
                    "anomalyco/rune",
                    "原生 GPU UI 框架与液态玻璃着色器",
                    RUNE_URL,
                    "已在浏览器打开 anomalyco/rune",
                    t,
                ))
                .child(credit_row(
                    "about-credit-lg",
                    "bilalgursen/liquid-glass",
                    "弹簧阻尼与光学折射交互参考",
                    LIQUID_GLASS_URL,
                    "已在浏览器打开 liquid-glass",
                    t,
                )),
        )
        .child(el().grow(1.0))
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .px(11.0)
                .py(8.5)
                .radius(11.0)
                .fill(t.surface_alt)
                .border(1.0, t.border)
                .child(
                    text("免责声明：本程序不包含任何原厂 InsydeDCHU.dll 或驱动文件，与 Clevo、Insyde 及各 OEM 厂商无官方关联。风扇、功耗与硬件开关存在一定风险，请确认机型兼容性后使用。")
                        .w_full()
                        .wrap()
                        .font(FONT_MICRO)
                        .color(t.text_muted),
                ),
        );

    row()
        .w_full()
        .h(476.0)
        .gap(16.0)
        .child(left_card)
        .child(right_card)
}

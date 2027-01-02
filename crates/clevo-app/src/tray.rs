use crate::icon_raster::render_blue_c_pixels;
use crate::state::AppState;
use clevo_core::{HardwareCapabilities, PowerMode};
use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};
use std::sync::Arc;

fn render_blue_c_rgba(size: usize) -> Vec<u8> {
    render_blue_c_pixels(size, false)
}

pub fn build_tray_icon() -> TrayIcon {
    let size = 32usize;
    TrayIcon::rgba(size as u32, size as u32, render_blue_c_rgba(size))
}

pub fn build_app_icon_png() -> Vec<u8> {
    let size = 128u32;
    let rgba = render_blue_c_rgba(size as usize);
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        if let Ok(mut writer) = encoder.write_header() {
            let _ = writer.write_image_data(&rgba);
        }
    }
    out
}

pub fn build_tray_menu(
    power_mode: PowerMode,
    turbo_fan: bool,
    caps: HardwareCapabilities,
) -> Vec<TrayItem> {
    let mut items = vec![TrayItem::action("show", "打开控制面板"), TrayItem::Separator];
    for mode in caps.supported_power_modes() {
        let (id, label) = match mode {
            PowerMode::Quiet => ("mode_quiet", "安静模式"),
            PowerMode::PowerSaving => ("mode_saving", "省电模式"),
            PowerMode::Entertainment => ("mode_entertainment", "娱乐模式"),
            PowerMode::Performance => ("mode_performance", "性能模式"),
        };
        items.push(TrayItem::check(id, label, power_mode == mode));
    }
    items.extend([
        TrayItem::Separator,
        TrayItem::check("turbo", "Turbo 强冷", turbo_fan),
        TrayItem::Separator,
        TrayItem::action("quit", "退出程序"),
    ]);
    items
}

pub fn create_tray(handle: AppHandle<AppState>) -> Option<Arc<Tray>> {
    let icon = build_tray_icon();
    let spec = TraySpec::new("com.clevo.controlpanel", "Clevo Control Panel", icon)
        .tooltip("Clevo Control Panel · 后台运行中")
        .menu(build_tray_menu(
            PowerMode::Entertainment,
            false,
            HardwareCapabilities::default(),
        ));

    let h = handle.clone();
    Tray::new(spec, move |ev| match ev {
        TrayEvent::Activate { .. } => {
            h.open();
        }
        TrayEvent::Menu(id) => match id.as_str() {
            "show" => h.open(),
            "mode_quiet" => h.update(|s, _| s.set_power_mode(PowerMode::Quiet)),
            "mode_saving" => h.update(|s, _| s.set_power_mode(PowerMode::PowerSaving)),
            "mode_entertainment" => h.update(|s, _| s.set_power_mode(PowerMode::Entertainment)),
            "mode_performance" => h.update(|s, _| s.set_power_mode(PowerMode::Performance)),
            "turbo" => h.update(|s, _| s.toggle_turbo()),
            "quit" => h.quit(),
            _ => {}
        },
        _ => {}
    })
    .ok()
    .map(Arc::new)
}

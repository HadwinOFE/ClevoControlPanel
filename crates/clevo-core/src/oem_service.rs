use std::process::Command;

pub const OEM_SERVICE_NAME: &str = "CCDCHUService";

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn format_sc_error(raw: &str) -> String {
    if raw.contains(" 1060:") || raw.contains("FAILED 1060") {
        return "服务未安装 (1060)".to_string();
    }
    if raw.contains(" 5:") || raw.contains("FAILED 5") {
        return "权限不足，请以管理员身份运行 (5)".to_string();
    }
    if raw.contains(" 1062:") || raw.contains("FAILED 1062") {
        return "服务当前未运行 (1062)".to_string();
    }
    if raw.contains(" 1056:") || raw.contains("FAILED 1056") {
        return "服务已在运行中 (1056)".to_string();
    }
    // Strip non-UTF8 replacement chars produced by non-UTF8 Windows console code pages (e.g. GBK).
    let cleaned: String = raw
        .chars()
        .filter(|&c| c != '\u{FFFD}')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        "操作失败".to_string()
    } else {
        cleaned
    }
}

fn run_sc(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("sc.exe");
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if output.status.success() {
        Ok(stdout)
    } else {
        let raw = format!("{stdout}{stderr}");
        Err(format_sc_error(raw.trim()))
    }
}

pub fn is_oem_service_installed() -> bool {
    match run_sc(&["query", OEM_SERVICE_NAME]) {
        Ok(out) => !out.contains("FAILED 1060") && !out.contains("(1060)"),
        Err(err) => !err.contains("1060"),
    }
}

pub fn is_oem_service_running() -> bool {
    match run_sc(&["query", OEM_SERVICE_NAME]) {
        Ok(out) => out.contains("STATE") && out.contains("RUNNING"),
        Err(_) => false,
    }
}

pub fn stop_oem_service() -> Result<(), String> {
    run_sc(&["stop", OEM_SERVICE_NAME]).map(|_| ())
}

pub fn start_oem_service() -> Result<(), String> {
    run_sc(&["start", OEM_SERVICE_NAME]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::format_sc_error;

    #[test]
    fn maps_sc_error_codes_without_mojibake() {
        assert_eq!(
            format_sc_error("[SC] StartService: OpenService \u{FFFD}\u{FFFD} 1060: \u{FFFD}\u{FFFD}"),
            "服务未安装 (1060)"
        );
        assert_eq!(
            format_sc_error("[SC] OpenService FAILED 5:\nAccess is denied."),
            "权限不足，请以管理员身份运行 (5)"
        );
        assert_eq!(
            format_sc_error("[SC] ControlService FAILED 1062:"),
            "服务当前未运行 (1062)"
        );
        assert_eq!(
            format_sc_error("[SC] StartService FAILED 1056:"),
            "服务已在运行中 (1056)"
        );
    }
}

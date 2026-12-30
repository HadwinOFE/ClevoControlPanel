use crate::constants;
use crate::models::HardwareCapabilities;
use crate::native::DchuTransport;

const KEYBOARD_TYPE_UNKNOWN: u8 = 0xFF;

/// Parses OEM BIOS Feature Table (`CMD 4, sub=8`) byte 17 power mode flags.
/// Returns `(mask, uses_quiet_plus)` where mask bits are:
/// bit 0 = Quiet, bit 1 = PowerSaving, bit 2 = Performance, bit 3 = Entertainment.
pub fn parse_feature_table_power_modes(resp: &[u8]) -> Option<(u8, bool)> {
    if resp.len() < 18 {
        return None;
    }
    let version = (u16::from(resp[0]) << 8) | u16::from(resp[1]);
    let b17 = resp[17];
    if (b17 & 0x0F) == 0 {
        return None;
    }
    let uses_quiet_plus = version == 0x0100 && ((b17 >> 7) & 1) != 0;
    let mut mask = b17 & 0x0F;
    if uses_quiet_plus {
        mask |= 0x01;
    }
    Some((mask, uses_quiet_plus))
}

fn aml_has_sub_case(slice: &[u8], sub: u8) -> bool {
    slice.windows(7).any(|w| {
        w[0] == 0x93
            && w[1] == 0x5F
            && w[2] == 0x54
            && w[3] == 0x5F
            && w[5] == 0x0A
            && w[6] == sub
    })
}

/// Scans raw ACPI DSDT AML bytes for the `CMD 121 (0x79)` dispatcher and reports
/// whether `sub` (e.g. `41` for fan anti-dust) is implemented. Returns `None`
/// if no recognized `CMD 121` block is present so callers can fail open.
pub fn dsdt_cmd121_supports_subcommand(dsdt: &[u8], sub: u8) -> Option<bool> {
    let mut pos = 0usize;
    while pos + 6 <= dsdt.len() {
        let w = &dsdt[pos..pos + 6];
        if w[0] == 0x93 && w[1] == 0x99 && w[3] == 0x00 && w[4] == 0x0A && w[5] == 0x79 {
            let reg = w[2];
            let search_start = pos + 6;
            let search_end = (pos + 8192).min(dsdt.len());
            let mut end = search_end;
            let mut j = search_start;
            while j + 6 <= search_end {
                let nw = &dsdt[j..j + 6];
                if nw[0] == 0x93
                    && nw[1] == 0x99
                    && nw[2] == reg
                    && nw[3] == 0x00
                    && nw[4] == 0x0A
                    && nw[5] != 0x79
                {
                    end = j;
                    break;
                }
                j += 1;
            }
            let block = &dsdt[search_start..end];
            if aml_has_sub_case(block, constants::SUB_POWER_MODE) {
                return Some(aml_has_sub_case(block, sub));
            }
            pos = search_start;
            continue;
        }
        pos += 1;
    }
    None
}

#[cfg(windows)]
pub(crate) fn read_host_dsdt_bytes() -> Option<Vec<u8>> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
        RegQueryValueExW,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open_subkey(root: HKEY, name: &str) -> Option<HKEY> {
        let wide = to_wide(name);
        let mut hkey: HKEY = std::ptr::null_mut();
        // SAFETY: Valid null-terminated wide string and aligned out pointer.
        let status = unsafe { RegOpenKeyExW(root, wide.as_ptr(), 0, KEY_READ, &mut hkey) };
        if status == ERROR_SUCCESS {
            Some(hkey)
        } else {
            None
        }
    }

    fn first_subkey_name(parent: HKEY) -> Option<String> {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        // SAFETY: `buf` is writable for `len` u16 elements.
        let status = unsafe {
            RegEnumKeyExW(
                parent,
                0,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if status == ERROR_SUCCESS && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }

    let mut cur = open_subkey(HKEY_LOCAL_MACHINE, r"HARDWARE\ACPI\DSDT")?;
    for _ in 0..3 {
        let next_name = match first_subkey_name(cur) {
            Some(n) => n,
            None => {
                unsafe { RegCloseKey(cur) };
                return None;
            }
        };
        let next = open_subkey(cur, &next_name);
        unsafe { RegCloseKey(cur) };
        cur = next?;
    }

    let val_name = to_wide("00000000");
    let mut size: u32 = 0;
    let mut kind: u32 = 0;
    // SAFETY: Querying required byte length with null data pointer.
    let q1 = unsafe {
        RegQueryValueExW(
            cur,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if q1 != ERROR_SUCCESS || size == 0 {
        unsafe { RegCloseKey(cur) };
        return None;
    }

    let mut data = vec![0u8; size as usize];
    // SAFETY: `data` has `size` writable bytes.
    let q2 = unsafe {
        RegQueryValueExW(
            cur,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            data.as_mut_ptr(),
            &mut size,
        )
    };
    unsafe { RegCloseKey(cur) };
    if q2 == ERROR_SUCCESS {
        data.truncate(size as usize);
        Some(data)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub(crate) fn read_host_dsdt_bytes() -> Option<Vec<u8>> {
    None
}

pub fn detect_capabilities(native: &dyn DchuTransport) -> HardwareCapabilities {
    let wmi96 = native.try_read_wmi(constants::CMD_WMI_FAN_OFFSET_CAP);
    let wmi122 = native.try_read_wmi(constants::CMD_BIOS_SPECIAL_FEATURE);

    let is_fanless = wmi122.is_some_and(|v| ((v >> 15) & 1) != 0);
    let supports_fan_offset = !wmi96.is_some_and(|v| ((v >> 10) & 1) != 0);

    let mut keyboard_type = KEYBOARD_TYPE_UNKNOWN;
    if native.try_read_wmi(constants::CMD_GET_SUPPORT_FEATURE).is_some() {
        let mut buffer = [0u8; constants::BUFFER_SIZE_256];
        if native.try_read_wmi_buffer(constants::CMD_HW_CAPABILITIES, &mut buffer) {
            keyboard_type = buffer[15];
        }
    }

    let has_keyboard_backlight = keyboard_type != 0;
    // 0 = NoLed, 1 = White-only; 6 (RGB15Color) and 22 (RGB15ColorCustom) also use SetAllColor RGB packets.
    let supports_rgb_keyboard = !matches!(keyboard_type, 0 | 1);
    let supports_per_key_rgb = matches!(keyboard_type, 3 | 19 | 35 | 51 | 243);

    let mut power_mode_mask = 0b1111u8;
    let mut uses_quiet_plus = false;
    let mut req = [0u8; constants::BUFFER_SIZE_256];
    req[0] = 8;
    let mut resp = [0u8; constants::BUFFER_SIZE_256];
    if native.try_send_command_ex(4, &req, &mut resp)
        && let Some((mask, qp)) = parse_feature_table_power_modes(&resp)
    {
        power_mode_mask = mask;
        uses_quiet_plus = qp;
    }

    let supports_anti_dust = !is_fanless
        && native
            .dsdt_supports_cmd121_sub(constants::SUB_ANTI_DUST)
            .unwrap_or(true);

    HardwareCapabilities {
        keyboard_type,
        has_keyboard_backlight,
        supports_rgb_keyboard,
        supports_per_key_rgb,
        is_fanless,
        supports_fan_control: !is_fanless,
        supports_fan_offset: supports_fan_offset && !is_fanless,
        power_mode_mask,
        uses_quiet_plus,
        supports_anti_dust,
    }
}

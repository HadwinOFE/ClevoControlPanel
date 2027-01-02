use crate::constants::{self, app_settings};
use libloading::{Library, Symbol};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

type FnGetDchuDataInteger = unsafe extern "system" fn(i32, *mut i32) -> i32;
type FnGetDchuDataBuffer = unsafe extern "system" fn(i32, *mut u8) -> i32;
type FnSetDchuData = unsafe extern "system" fn(i32, *const u8, i32) -> i32;
type FnSetDchuDataEx = unsafe extern "system" fn(i32, *const u8, i32, *mut u8) -> i32;
type FnReadAppSettings = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;
type FnWriteAppSettings = unsafe extern "system" fn(i32, i32, i32, *const u8) -> i32;

/// Abstraction over DCHU/EC transport for live hardware and unit tests.
pub trait DchuTransport: Send + Sync {
    fn probe(&self) -> bool;
    fn read_telemetry(&self, buffer: &mut [u8]) -> i32;
    fn try_read_wmi(&self, command: i32) -> Option<i32>;
    fn try_read_wmi_buffer(&self, command: i32, buffer: &mut [u8]) -> bool;
    fn try_read_settings(&self, key: i32, length: usize) -> Option<Vec<u8>>;
    fn try_write_settings(&self, key: i32, data: &[u8]) -> bool;
    fn try_send_command(&self, command: i32, payload: &[u8]) -> bool;
    fn try_send_command_ex(&self, _command: i32, _payload: &[u8], _out_buf: &mut [u8]) -> bool {
        false
    }
    fn last_error_detail(&self) -> Option<String> {
        None
    }
    fn sync_os_power_policy(&self, _mode: crate::models::PowerMode) {}
    fn dsdt_supports_cmd121_sub(&self, _sub: u8) -> Option<bool> {
        None
    }
}

struct LoadedDchu {
    _lib: Library,
    path: PathBuf,
    get_int: FnGetDchuDataInteger,
    get_buf: FnGetDchuDataBuffer,
    set_data: FnSetDchuData,
    set_data_ex: Option<FnSetDchuDataEx>,
    read_settings: FnReadAppSettings,
    write_settings: FnWriteAppSettings,
}

// SAFETY: Every call through LoadedDchu is serialized behind DchuNative::lock.
unsafe impl Send for LoadedDchu {}
unsafe impl Sync for LoadedDchu {}

fn select_preferred_candidate<T>(candidates: impl IntoIterator<Item = (T, bool)>) -> Option<T> {
    let mut fallback: Option<T> = None;
    for (item, has_data_ex) in candidates {
        if has_data_ex {
            return Some(item);
        }
        if fallback.is_none() {
            fallback = Some(item);
        }
    }
    fallback
}

impl LoadedDchu {
    fn load_from_path(path: &PathBuf) -> Option<Self> {
        // SAFETY: Loading OEM InsydeDCHU.dll from known local or OEM paths.
        let lib = unsafe { Library::new(path) }.ok()?;
        unsafe {
            let get_int: Symbol<FnGetDchuDataInteger> =
                lib.get(b"GetDCHU_Data_Integer\0").ok()?;
            let get_buf: Symbol<FnGetDchuDataBuffer> =
                lib.get(b"GetDCHU_Data_Buffer\0").ok()?;
            let set_data: Symbol<FnSetDchuData> = lib.get(b"SetDCHU_Data\0").ok()?;
            let set_data_ex = lib
                .get::<FnSetDchuDataEx>(b"SetDCHU_DataEx\0")
                .ok()
                .map(|s| *s);
            let read_settings: Symbol<FnReadAppSettings> =
                lib.get(b"ReadAppSettings\0").ok()?;
            let write_settings: Symbol<FnWriteAppSettings> =
                lib.get(b"WriteAppSettings\0").ok()?;

            Some(Self {
                path: path.clone(),
                get_int: *get_int,
                get_buf: *get_buf,
                set_data: *set_data,
                set_data_ex,
                read_settings: *read_settings,
                write_settings: *write_settings,
                _lib: lib,
            })
        }
    }

    fn try_load() -> Option<Self> {
        let loaded = candidate_dll_paths()
            .into_iter()
            .filter(|p| p.exists())
            .filter_map(|p| {
                let dchu = Self::load_from_path(&p)?;
                let has_ex = dchu.set_data_ex.is_some();
                Some((dchu, has_ex))
            });
        select_preferred_candidate(loaded)
    }
}

fn candidate_dll_paths() -> Vec<PathBuf> {
    let mut paths = vec![
        // 1. Prefer newer ControlCenter DCHU/AppInstall DLLs that export SetDCHU_DataEx,
        //    then fall back to System32 / DriverStore / root ControlCenter DLLs.
        PathBuf::from(r"C:\Program Files (x86)\ControlCenter\DCHU\InsydeDCHU.dll"),
        PathBuf::from(r"C:\Program Files\ControlCenter\DCHU\InsydeDCHU.dll"),
        PathBuf::from(r"C:\Program Files (x86)\ControlCenter\AppInstall\InsydeDCHU.dll"),
        PathBuf::from(r"C:\Windows\System32\InsydeDCHU.dll"),
    ];
    if let Ok(entries) = std::fs::read_dir(r"C:\Windows\System32\DriverStore\FileRepository") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.contains("dchu")
                || name.contains("clevo")
                || name.contains("insyde")
                || name.contains("acpibridge")
            {
                let candidate = entry.path().join("InsydeDCHU.dll");
                if candidate.exists() {
                    paths.push(candidate);
                }
            }
        }
    }
    paths.push(PathBuf::from(
        r"C:\Program Files (x86)\ControlCenter\InsydeDCHU.dll",
    ));
    paths.push(PathBuf::from(
        r"C:\Program Files\ControlCenter\InsydeDCHU.dll",
    ));

    // 2. Fall back to bundled DLL beside the executable or workspace.
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        paths.push(dir.join("InsydeDCHU.dll"));
        // Also check workspace `dist/InsydeDCHU.dll` when running from `target/{debug,release}`
        if let Some(target_dir) = dir.parent()
            && let Some(root_dir) = target_dir.parent()
        {
            paths.push(root_dir.join("dist").join("InsydeDCHU.dll"));
            paths.push(root_dir.join("InsydeDCHU.dll"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(cwd.join("InsydeDCHU.dll"));
        paths.push(cwd.join("dist").join("InsydeDCHU.dll"));
    }
    paths
}

fn interpret_dchu_send_result(used_ex: bool, rc: i32, last_err: u32) -> bool {
    if used_ex {
        rc != 0 && last_err == 0
    } else {
        rc != 0 || last_err == 0
    }
}

struct DchuScratch {
    req: Box<[u8; 4096]>,
    resp: Box<[u8; 4096]>,
}

impl DchuScratch {
    fn new() -> Self {
        Self {
            req: Box::new([0u8; 4096]),
            resp: Box::new([0u8; 4096]),
        }
    }
}

/// Production transport for InsydeDCHU.dll. Serializes every native call so the
/// ACPI bridge is never entered concurrently.
pub struct DchuNative {
    lock: Mutex<DchuScratch>,
    lib: OnceLock<Option<LoadedDchu>>,
}

impl DchuNative {
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<DchuNative> = OnceLock::new();
        INSTANCE.get_or_init(|| Self {
            lock: Mutex::new(DchuScratch::new()),
            lib: OnceLock::new(),
        })
    }

    fn loaded(&self) -> Option<&LoadedDchu> {
        self.lib.get_or_init(LoadedDchu::try_load).as_ref()
    }

    pub fn detected_dll_path(&self) -> Option<String> {
        self.loaded().map(|d| d.path.display().to_string())
    }

    pub fn supports_extended_commands(&self) -> bool {
        self.loaded().is_some_and(|d| d.set_data_ex.is_some())
    }
}

impl DchuTransport for DchuNative {
    fn probe(&self) -> bool {
        let Some(dchu) = self.loaded() else {
            return false;
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut buf = [0u8; constants::BUFFER_SIZE_256];
        // SAFETY: `buf` is 256 bytes as required by GetDCHU_Data_Buffer(12, ...).
        let status = unsafe { (dchu.get_buf)(constants::CMD_FAN_TELEMETRY, buf.as_mut_ptr()) };
        if status != 0 {
            return true;
        }
        let mut feature = 0i32;
        // SAFETY: `feature` is a valid aligned i32 pointer.
        unsafe { (dchu.get_int)(constants::CMD_GET_SUPPORT_FEATURE, &mut feature) != 0 }
    }

    fn read_telemetry(&self, buffer: &mut [u8]) -> i32 {
        if buffer.len() < constants::BUFFER_SIZE_256 {
            return 0;
        }
        let Some(dchu) = self.loaded() else {
            return 0;
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: `buffer` is at least 256 bytes.
        unsafe { (dchu.get_buf)(constants::CMD_FAN_TELEMETRY, buffer.as_mut_ptr()) }
    }

    fn try_read_wmi(&self, command: i32) -> Option<i32> {
        let dchu = self.loaded()?;
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut value = 0i32;
        // SAFETY: `value` is a valid i32 pointer.
        let ok = unsafe { (dchu.get_int)(command, &mut value) != 0 };
        ok.then_some(value)
    }

    fn try_read_wmi_buffer(&self, command: i32, buffer: &mut [u8]) -> bool {
        if buffer.len() < constants::BUFFER_SIZE_256 {
            return false;
        }
        let Some(dchu) = self.loaded() else {
            return false;
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: `buffer` is at least 256 bytes.
        unsafe { (dchu.get_buf)(command, buffer.as_mut_ptr()) != 0 }
    }

    fn try_read_settings(&self, key: i32, length: usize) -> Option<Vec<u8>> {
        if key < 0 || length == 0 || length > 256 {
            return None;
        }
        let dchu = self.loaded()?;
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = vec![0u8; length];
        let page = app_settings::page(key);
        let offset = app_settings::offset(key);
        // SAFETY: `out` has `length` writable bytes.
        let ok = unsafe {
            (dchu.read_settings)(page, offset, length as i32, out.as_mut_ptr()) != 0
        };
        ok.then_some(out)
    }

    fn try_write_settings(&self, key: i32, data: &[u8]) -> bool {
        if key < 0 || data.is_empty() || data.len() > 256 {
            return false;
        }
        let Some(dchu) = self.loaded() else {
            return false;
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let page = app_settings::page(key);
        let offset = app_settings::offset(key);
        // SAFETY: `data` has `data.len()` readable bytes.
        unsafe {
            (dchu.write_settings)(page, offset, data.len() as i32, data.as_ptr()) != 0
        }
    }

    fn try_send_command(&self, command: i32, payload: &[u8]) -> bool {
        if payload.is_empty() {
            return false;
        }
        let Some(dchu) = self.loaded() else {
            return false;
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::{GetLastError, SetLastError};
            unsafe { SetLastError(0) };
            // SAFETY: Follow OEM FnKey.exe by using SetDCHU_Data for standard command writes
            // (121:*, 79, 103, ...). SetDCHU_DataEx always returns `command` even when
            // DeviceIoControl fails, whereas SetDCHU_Data returns the ACPI integer directly.
            let rc = unsafe { (dchu.set_data)(command, payload.as_ptr(), payload.len() as i32) };
            let err = unsafe { GetLastError() };
            interpret_dchu_send_result(false, rc, err)
        }
        #[cfg(not(windows))]
        {
            // SAFETY: `payload` has `payload.len()` readable bytes.
            unsafe { (dchu.set_data)(command, payload.as_ptr(), payload.len() as i32) != 0 }
        }
    }

    fn try_send_command_ex(&self, command: i32, payload: &[u8], out_buf: &mut [u8]) -> bool {
        if payload.is_empty() || out_buf.len() < constants::BUFFER_SIZE_256 {
            return false;
        }
        let Some(dchu) = self.loaded() else {
            return false;
        };
        let Some(set_data_ex) = dchu.set_data_ex else {
            return false;
        };
        let mut scratch = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut large_req: Option<Vec<u8>> = None;
        let req_ptr = if payload.len() <= scratch.req.len() {
            scratch.req.fill(0);
            scratch.req[..payload.len()].copy_from_slice(payload);
            scratch.req.as_ptr()
        } else {
            let mut req = vec![0u8; payload.len()];
            req.copy_from_slice(payload);
            let ptr = req.as_ptr();
            large_req = Some(req);
            ptr
        };
        scratch.resp.fill(0);
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::{GetLastError, SetLastError};
            unsafe { SetLastError(0) };
            // SAFETY: `req_ptr` points to a zeroed buffer of at least `payload.len()` bytes
            // (and 4096 bytes for standard payloads); `resp` is 4096 zeroed bytes so larger
            // EC replies cannot overflow.
            let rc = unsafe {
                set_data_ex(
                    command,
                    req_ptr,
                    payload.len() as i32,
                    scratch.resp.as_mut_ptr(),
                )
            };
            let err = unsafe { GetLastError() };
            drop(large_req);
            let copy_len = out_buf.len().min(scratch.resp.len());
            out_buf[..copy_len].copy_from_slice(&scratch.resp[..copy_len]);
            interpret_dchu_send_result(true, rc, err)
        }
        #[cfg(not(windows))]
        {
            // SAFETY: `req_ptr` points to a zeroed buffer of at least `payload.len()` bytes
            // (and 4096 bytes for standard payloads); `resp` is 4096 zeroed bytes so larger
            // EC replies cannot overflow.
            let rc = unsafe {
                set_data_ex(
                    command,
                    req_ptr,
                    payload.len() as i32,
                    scratch.resp.as_mut_ptr(),
                )
            };
            drop(large_req);
            let copy_len = out_buf.len().min(scratch.resp.len());
            out_buf[..copy_len].copy_from_slice(&scratch.resp[..copy_len]);
            rc != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{interpret_dchu_send_result, select_preferred_candidate};

    #[test]
    fn prefers_candidate_with_set_dchu_data_ex() {
        assert_eq!(
            select_preferred_candidate([("old_driverstore", false), ("new_dchu", true)]),
            Some("new_dchu")
        );
        assert_eq!(
            select_preferred_candidate([("first_basic", false), ("second_basic", false)]),
            Some("first_basic")
        );
        assert_eq!(
            select_preferred_candidate([("first_ex", true), ("second_ex", true)]),
            Some("first_ex")
        );
        assert_eq!(select_preferred_candidate::<&str>([]), None);
    }

    #[test]
    fn interprets_zero_return_with_no_win32_error_as_success() {
        assert!(interpret_dchu_send_result(true, 121, 0));
        assert!(!interpret_dchu_send_result(true, 0, 0));
        assert!(!interpret_dchu_send_result(true, 121, 5));
        assert!(interpret_dchu_send_result(false, 0, 0));
        assert!(!interpret_dchu_send_result(false, 0, 5));
        assert!(interpret_dchu_send_result(false, 121, 0));
    }
}

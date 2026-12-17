mod abi;
mod config;
mod game;
mod menu;

use abi::{Api, Handle, Host, PluginInfo, StrView};
use std::ffi::c_void;
use std::sync::Mutex;
use std::time::Instant;

struct Session {
    host: usize,
    api: Api,
    tick: Handle,
    key: Handle,
    config: config::Config,
    config_path: std::path::PathBuf,
    config_dirty: bool,
    menu_ticks: u32,
    menu_attached: bool,
    menu_error: Option<String>,
    game: game::State,
    started: Instant,
    native_ready: bool,
    failed: bool,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
struct KeyState {
    hotkey: u32,
    down: bool,
    pressed: bool,
    cancel: bool,
    walk: bool,
}

static KEYS: Mutex<KeyState> = Mutex::new(KeyState {
    hotkey: b'N' as u32,
    down: false,
    pressed: false,
    cancel: false,
    walk: false,
});

fn set_hotkey(hotkey: u32) {
    if let Ok(mut keys) = KEYS.lock() {
        keys.hotkey = hotkey;
        keys.down = false;
        keys.pressed = false;
    }
}

unsafe extern "C" fn on_key(_: *mut c_void, key: u32, down: i32, modifiers: u32) {
    let active = down != 0;
    let Ok(mut keys) = KEYS.lock() else {
        return;
    };
    if key == keys.hotkey {
        keys.down = active;
    }
    if !active || modifiers & 8 != 0 {
        return;
    }
    if key == keys.hotkey {
        keys.pressed = true;
    } else if key == 0x20 || key == 0x08 {
        keys.cancel = true;
    } else if key == b'W' as u32 || key == b'S' as u32 {
        keys.walk = true;
    }
}

unsafe extern "C" fn on_tick(_: *mut c_void, _: f64) {
    let menu_attempt = {
        let Ok(mut guard) = SESSION.lock() else {
            return;
        };
        let Some(s) = guard.as_mut() else {
            return;
        };
        let changed = menu::apply(&mut s.config);
        if changed {
            s.config_dirty = true;
        }
        s.menu_ticks = s.menu_ticks.wrapping_add(1);
        if s.config_dirty && (changed || s.menu_ticks % 120 == 1 || s.menu_ticks == 0) {
            save_config(s);
        }
        if !s.menu_attached && s.menu_ticks % 120 == 1 {
            Some((s.config.clone(), s.api))
        } else {
            None
        }
    };
    if let Some((config, api)) = menu_attempt {
        let result = menu::try_attach(&config, api);
        if let Ok(mut guard) = SESSION.lock()
            && let Some(s) = guard.as_mut()
        {
            match result {
                Ok(true) => {
                    s.menu_attached = true;
                    s.menu_error = None;
                    api.log(2, "VIPiss: settings registered in VISE Menu");
                }
                Ok(false) => {
                    let error = "VISE Menu not available; using current settings".to_owned();
                    if s.menu_error.as_ref() != Some(&error) {
                        api.log(3, &format!("VIPiss: {error}"));
                        s.menu_error = Some(error);
                    }
                }
                Err(error) => {
                    if s.menu_error.as_ref() != Some(&error) {
                        api.log(3, &format!("VIPiss: menu registration: {error}"));
                        s.menu_error = Some(error);
                    }
                }
            }
        }
    }
    let Ok(mut guard) = SESSION.lock() else {
        return;
    };
    let Some(s) = guard.as_mut() else {
        return;
    };
    if s.failed {
        return;
    }
    match s.api.capability("natives") {
        Ok(true) => {
            if !s.native_ready {
                s.api.log(2, "VIPiss: native bridge ready");
                s.native_ready = true;
            }
        }
        Ok(false) => {
            if s.native_ready {
                s.api.log(3, "VIPiss: native bridge unavailable; waiting");
                s.native_ready = false;
            }
            if let Ok(mut keys) = KEYS.lock() {
                keys.pressed = false;
                keys.cancel = false;
                keys.walk = false;
            }
            return;
        }
        Err(status) => {
            s.api
                .log(4, &format!("VIPiss: capability query failed ({status})"));
            s.failed = true;
            return;
        }
    }
    let input = {
        let Ok(mut keys) = KEYS.lock() else {
            s.api.log(4, "VIPiss: keyboard state lock poisoned");
            s.failed = true;
            return;
        };
        let input = game::Input {
            pressed: keys.pressed,
            held: keys.down,
            cancel: keys.cancel,
            walk: keys.walk,
        };
        keys.pressed = false;
        keys.cancel = false;
        keys.walk = false;
        input
    };
    if let Err(error) = s.game.tick(
        s.api,
        &s.config,
        input,
        s.started.elapsed().as_millis() as u64,
    ) {
        s.api
            .log(4, &format!("VIPiss: {error}; plugin tick stopped"));
        s.failed = true;
    }
}

fn save_config(s: &mut Session) {
    match config::save(&s.config_path, &s.config) {
        Ok(()) => s.config_dirty = false,
        Err(error) => s
            .api
            .log(4, &format!("VIPiss: could not save settings: {error}")),
    }
}

#[cfg(windows)]
fn plugin_path() -> Result<std::path::PathBuf, String> {
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, path: *mut u16, size: u32) -> u32;
    }
    let mut module = std::ptr::null_mut();
    if unsafe { GetModuleHandleExW(6, plugin_path as *const () as *const u16, &mut module) } == 0 {
        return Err(format!(
            "GetModuleHandleExW: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut buffer = vec![0u16; 32768];
    let n =
        unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if n == 0 || n >= buffer.len() {
        return Err(format!(
            "GetModuleFileNameW: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(std::path::PathBuf::from(std::ffi::OsString::from_wide(
        &buffer[..n],
    )))
}

#[cfg(unix)]
fn plugin_path() -> Result<std::path::PathBuf, String> {
    use std::ffi::{CStr, c_char};
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct DlInfo {
        name: *const c_char,
        base: *mut c_void,
        symbol: *const c_char,
        address: *mut c_void,
    }
    #[link(name = "dl")]
    unsafe extern "C" {
        fn dladdr(address: *const c_void, info: *mut DlInfo) -> i32;
    }
    let mut info = DlInfo {
        name: std::ptr::null(),
        base: std::ptr::null_mut(),
        symbol: std::ptr::null(),
        address: std::ptr::null_mut(),
    };
    if unsafe { dladdr(plugin_path as *const () as *const c_void, &mut info) } == 0
        || info.name.is_null()
    {
        return Err("dladdr could not locate plugin".into());
    }
    let bytes = unsafe { CStr::from_ptr(info.name) }.to_bytes();
    Ok(std::path::PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
}

fn config_path() -> Result<std::path::PathBuf, String> {
    let path = plugin_path()?;
    let mut dir = path.parent().ok_or("plugin has no parent directory")?;
    if dir
        .file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case(".vise-hot"))
    {
        dir = dir.parent().ok_or("shadow directory has no parent")?;
    }
    Ok(dir.join("VIPiss.json"))
}

#[unsafe(no_mangle)]
/// # Safety
/// The host must provide valid ABI header and plugin-info pointers.
pub unsafe extern "C" fn vise_plugin_init(host: *const Host, info: *mut PluginInfo) -> i32 {
    if host.is_null() || info.is_null() {
        return abi::INVALID;
    }
    // Read the ABI header before referencing fields that may not exist on an older host.
    let size = unsafe { std::ptr::addr_of!((*host).size).read() } as usize;
    let major = unsafe { std::ptr::addr_of!((*host).major).read() };
    let minor = unsafe { std::ptr::addr_of!((*host).minor).read() };
    if major != 1 || minor < 4 || size < std::mem::size_of::<Host>() {
        return abi::ABI_MISMATCH;
    }
    let h = unsafe { &*host };
    let (
        Some(log),
        Some(invoke),
        Some(query),
        Some(reg_tick),
        Some(unreg_tick),
        Some(reg_key),
        Some(_),
    ) = (
        h.log,
        h.invoke,
        h.query,
        h.register_tick,
        h.unregister_tick,
        h.register_key,
        h.unregister_key,
    )
    else {
        return abi::NOT_SUPPORTED;
    };
    let api = Api {
        ctx: h.ctx as usize,
        log,
        invoke,
        query,
    };
    for cap in ["script_tick", "keyboard"] {
        match api.capability(cap) {
            Ok(true) => {}
            Ok(false) => {
                api.log(4, &format!("VIPiss: missing {cap} capability"));
                return abi::NOT_SUPPORTED;
            }
            Err(s) => {
                api.log(4, &format!("VIPiss: {cap} query failed ({s})"));
                return s;
            }
        }
    }
    let (path, cfg) =
        match config_path().and_then(|path| config::load(&path).map(|cfg| (path, cfg))) {
            Ok(result) => result,
            Err(error) => {
                api.log(4, &format!("VIPiss: configuration error: {error}"));
                return abi::INVALID;
            }
        };
    let Ok(mut slot) = SESSION.lock() else {
        api.log(4, "VIPiss: session lock poisoned");
        return 8;
    };
    if slot.is_some() {
        return abi::ALREADY;
    }
    match KEYS.lock() {
        Ok(mut keys) => {
            *keys = KeyState {
                hotkey: cfg.hotkey,
                down: false,
                pressed: false,
                cancel: false,
                walk: false,
            }
        }
        Err(_) => {
            api.log(4, "VIPiss: keyboard state lock poisoned");
            return 8;
        }
    }
    menu::start();
    let mut tick = Handle::default();
    let status = unsafe { reg_tick(h.ctx, Some(on_tick), std::ptr::null_mut(), &mut tick) };
    if status != abi::OK {
        menu::stop(api);
        api.log(4, &format!("VIPiss: tick registration failed ({status})"));
        return status;
    }
    let mut key = Handle::default();
    let status = unsafe { reg_key(h.ctx, Some(on_key), std::ptr::null_mut(), &mut key) };
    if status != abi::OK {
        menu::stop(api);
        let rollback = unsafe { unreg_tick(h.ctx, tick) };
        if rollback != abi::OK {
            api.log(4, &format!("VIPiss: tick rollback failed ({rollback})"));
        }
        api.log(
            4,
            &format!("VIPiss: keyboard registration failed ({status})"),
        );
        return status;
    }
    *slot = Some(Session {
        host: host as usize,
        api,
        tick,
        key,
        config: cfg,
        config_path: path,
        config_dirty: false,
        menu_ticks: 0,
        menu_attached: false,
        menu_error: None,
        game: game::State::default(),
        started: Instant::now(),
        native_ready: false,
        failed: false,
    });
    unsafe {
        info.write(PluginInfo {
            size: std::mem::size_of::<PluginInfo>() as u32,
            major: 1,
            minor: 4,
            name: StrView::new("VIPiss"),
            version: StrView::new("1.0.0-rust"),
            author: StrView::new("JasonPissMod Contributors"),
        })
    };
    api.log(2, "VIPiss: VISE plugin initialized");
    #[cfg(unix)]
    api.log(3, "VIPiss: Linux VISE builds may not dispatch keyboard events; hotkeys require a host with keyboard event delivery");
    abi::OK
}

#[unsafe(no_mangle)]
/// # Safety
/// The host pointer must be the same valid table passed to successful initialization.
pub unsafe extern "C" fn vise_plugin_shutdown(host: *const Host) {
    let Ok(mut slot) = SESSION.lock() else {
        return;
    };
    if !slot.as_ref().is_some_and(|s| s.host == host as usize) {
        return;
    }
    let mut s = slot.take().expect("checked above");
    drop(slot);
    let h = unsafe { &*host };
    if let Some(unregister) = h.unregister_key {
        let status = unsafe { unregister(h.ctx, s.key) };
        if status != abi::OK {
            s.api
                .log(3, &format!("VIPiss: unregister key failed ({status})"));
        }
    }
    if let Some(unregister) = h.unregister_tick {
        let status = unsafe { unregister(h.ctx, s.tick) };
        if status != abi::OK {
            s.api
                .log(3, &format!("VIPiss: unregister tick failed ({status})"));
        }
        menu::stop(s.api);
        if menu::apply(&mut s.config) {
            s.config_dirty = true;
        }
        if s.config_dirty {
            save_config(&mut s);
        }
    }
    s.api.log(2, "VIPiss: VISE plugin shutdown");
}

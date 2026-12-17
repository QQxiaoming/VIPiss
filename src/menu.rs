use crate::{abi, config::Config};
#[cfg(any(windows, test))]
use std::ffi::{c_char, c_void};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(any(windows, test))]
type Callback = unsafe extern "C" fn(*mut c_void, i32);
#[cfg(any(windows, test))]
type Submenu = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *mut u64) -> i32;
type Unregister = unsafe extern "C" fn(u64) -> i32;
#[cfg(any(windows, test))]
type Toggle = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    *const c_char,
    i32,
    Option<Callback>,
    *mut c_void,
    *mut u64,
) -> i32;
#[cfg(any(windows, test))]
type Integer = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    *const c_char,
    i32,
    i32,
    i32,
    i32,
    Option<Callback>,
    *mut c_void,
    *mut u64,
) -> i32;

#[cfg(any(windows, test))]
#[repr(C)]
struct Header {
    size: u32,
    major: u16,
    minor: u16,
}

#[cfg(any(windows, test))]
#[repr(C)]
struct Extension {
    header: Header,
    submenu: Option<Submenu>,
    unregister_submenu: Option<Unregister>,
    action: Option<abi::Opaque>,
    toggle: Option<Toggle>,
    unregister_item: Option<Unregister>,
    set_toggle: Option<abi::Opaque>,
    is_open: Option<abi::Opaque>,
    integer: Option<Integer>,
}

struct Attachment {
    unregister_submenu: Unregister,
    unregister_item: Unregister,
    submenu: u64,
    items: Vec<u64>,
    module: usize,
}

static ATTACHMENT: Mutex<Option<Attachment>> = Mutex::new(None);
static EPOCH: AtomicUsize = AtomicUsize::new(0);
static PENDING: Mutex<[i32; 7]> = Mutex::new([-1; 7]);

pub fn start() {
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    *pending = [-1; 7];
    // Odd epochs accept callbacks; even epochs reject callbacks after shutdown.
    EPOCH.fetch_add(1, Ordering::SeqCst);
}

#[cfg(any(windows, test))]
unsafe extern "C" fn changed(user: *mut c_void, value: i32) {
    let binding = user as usize;
    let index = binding & 7;
    let epoch = binding >> 3;
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if index >= pending.len() || EPOCH.load(Ordering::SeqCst) != epoch || epoch & 1 == 0 {
        return;
    }
    if (index == 0 && (1..=254).contains(&value)) || (index != 0 && (0..=1).contains(&value)) {
        pending[index] = value;
    }
}

pub fn apply(config: &mut Config) -> bool {
    let mut dirty = false;
    let values = {
        let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::replace(&mut *pending, [-1; 7])
    };
    for (index, value) in values.into_iter().enumerate() {
        if value < 0 {
            continue;
        }
        let old_hotkey = config.hotkey;
        match index {
            0 => config.hotkey = value as u32,
            1 => config.hold = value != 0,
            2 => config.walk = value != 0,
            3 => config.anywhere = value != 0,
            4 => config.jason_only = value != 0,
            5 => config.reactions = value != 0,
            6 => config.wanted = value != 0,
            _ => unreachable!(),
        }
        if old_hotkey != config.hotkey {
            crate::set_hotkey(config.hotkey);
        }
        dirty = true;
    }
    dirty
}

fn rollback(attachment: &Attachment, api: abi::Api) {
    for &item in attachment.items.iter().rev() {
        let status = unsafe { (attachment.unregister_item)(item) };
        if status != abi::OK {
            api.log(3, &format!("VIPiss: menu item removal failed ({status})"));
        }
    }
    let status = unsafe { (attachment.unregister_submenu)(attachment.submenu) };
    if status != abi::OK {
        api.log(3, &format!("VIPiss: menu removal failed ({status})"));
    }
}

#[cfg(any(windows, test))]
unsafe fn register(
    ext: *const Header,
    module: usize,
    config: &Config,
    api: abi::Api,
) -> Result<Attachment, String> {
    if ext.is_null() {
        return Err("menu extension returned null".into());
    }
    let header = unsafe { &*ext };
    if header.major != 1
        || header.minor < 2
        || (header.size as usize) < std::mem::size_of::<Extension>()
    {
        return Err("menu extension ABI 1.2 or newer is required".into());
    }
    let ext = unsafe { &*ext.cast::<Extension>() };
    let (
        Some(submenu),
        Some(unregister_submenu),
        Some(toggle),
        Some(unregister_item),
        Some(integer),
    ) = (
        ext.submenu,
        ext.unregister_submenu,
        ext.toggle,
        ext.unregister_item,
        ext.integer,
    )
    else {
        return Err("menu extension is missing required functions".into());
    };
    let page = c"vipiss";
    let mut attachment = Attachment {
        unregister_submenu,
        unregister_item,
        submenu: 0,
        items: Vec::new(),
        module,
    };
    let status = unsafe {
        submenu(
            page.as_ptr(),
            c"VIPiss".as_ptr(),
            c"VIPiss settings".as_ptr(),
            &mut attachment.submenu,
        )
    };
    if status != abi::OK {
        return Err(format!("register_submenu failed ({status})"));
    }
    let epoch = EPOCH.load(Ordering::SeqCst);
    let mut item = 0;
    let status = unsafe {
        integer(
            page.as_ptr(),
            c"Hotkey VK".as_ptr(),
            c"Windows virtual-key code, 78 = N (1-254).".as_ptr(),
            config.hotkey as i32,
            1,
            254,
            1,
            Some(changed),
            (epoch << 3) as *mut c_void,
            &mut item,
        )
    };
    if status != abi::OK {
        rollback(&attachment, api);
        return Err(format!("register hotkey failed ({status})"));
    }
    attachment.items.push(item);
    let toggles = [
        (
            c"Hold to pee",
            c"Hold the hotkey rather than toggle.",
            config.hold,
        ),
        (
            c"Walk to cancel",
            c"Walking cancels the scenario.",
            config.walk,
        ),
        (
            c"Force anywhere",
            c"Start the scenario at the current position.",
            config.anywhere,
        ),
        (
            c"Jason only",
            c"Exclude Lucia; allow Jason and other male peds.",
            config.jason_only,
        ),
        (
            c"NPC reactions",
            c"Enable nearby NPC reactions.",
            config.reactions,
        ),
        (
            c"Police wanted",
            c"Police witnesses can cause a wanted level.",
            config.wanted,
        ),
    ];
    for (index, (label, description, initial)) in toggles.into_iter().enumerate() {
        let mut item = 0;
        let binding = (epoch << 3) | (index + 1);
        let status = unsafe {
            toggle(
                page.as_ptr(),
                label.as_ptr(),
                description.as_ptr(),
                i32::from(initial),
                Some(changed),
                binding as *mut c_void,
                &mut item,
            )
        };
        if status != abi::OK {
            rollback(&attachment, api);
            return Err(format!(
                "register {} failed ({status})",
                label.to_string_lossy()
            ));
        }
        attachment.items.push(item);
    }
    Ok(attachment)
}

#[cfg(windows)]
mod platform {
    use super::*;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut *mut c_void) -> i32;
        fn GetProcAddress(
            module: *mut c_void,
            name: *const u8,
        ) -> Option<unsafe extern "system" fn()>;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }
    pub fn attach(config: &Config, api: abi::Api) -> Result<Option<Attachment>, String> {
        let name: Vec<u16> = "vise-menu.asi\0".encode_utf16().collect();
        let mut module = std::ptr::null_mut();
        if unsafe { GetModuleHandleExW(0, name.as_ptr(), &mut module) } == 0 {
            return Ok(None);
        }
        let result = (|| {
            let symbol = unsafe { GetProcAddress(module, c"vise_menu_get_ext_v1".as_ptr().cast()) }
                .ok_or("vise-menu has no extension export")?;
            let get_ext: unsafe extern "C" fn() -> *const Header =
                unsafe { std::mem::transmute(symbol) };
            // The menu can have copied a callback before it unregisters a row.
            let mut self_module = std::ptr::null_mut();
            if unsafe {
                GetModuleHandleExW(5, changed as *const () as *const u16, &mut self_module)
            } == 0
            {
                return Err(format!(
                    "cannot pin callback module: {}",
                    std::io::Error::last_os_error()
                ));
            }
            unsafe { register(get_ext(), module as usize, config, api) }.map(Some)
        })();
        if !matches!(result, Ok(Some(_))) {
            unsafe {
                FreeLibrary(module);
            }
        }
        result
    }
    pub fn release(module: usize, api: abi::Api) {
        if unsafe { FreeLibrary(module as *mut c_void) } == 0 {
            api.log(
                3,
                &format!(
                    "VIPiss: failed to release VISE Menu module: {}",
                    std::io::Error::last_os_error()
                ),
            );
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;
    pub fn attach(_: &Config, _: abi::Api) -> Result<Option<Attachment>, String> {
        Ok(None)
    }
    pub fn release(_: usize, _: abi::Api) {}
}

pub fn try_attach(config: &Config, api: abi::Api) -> Result<bool, String> {
    let mut slot = ATTACHMENT.lock().map_err(|_| "menu lock poisoned")?;
    if EPOCH.load(Ordering::SeqCst) & 1 == 0 || slot.is_some() {
        return Ok(slot.is_some());
    }
    if let Some(attachment) = platform::attach(config, api)? {
        *slot = Some(attachment);
        return Ok(true);
    }
    Ok(false)
}

pub fn stop(api: abi::Api) {
    {
        let _pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        EPOCH.fetch_add(1, Ordering::SeqCst);
    }
    match ATTACHMENT.lock() {
        Ok(mut slot) => {
            if let Some(attachment) = slot.take() {
                rollback(&attachment, api);
                platform::release(attachment.module, api);
            }
        }

        Err(_) => api.log(4, "VIPiss: menu lock poisoned during shutdown"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[derive(Default)]
    struct Mock {
        rows: Vec<(String, i32, usize)>,
        removed: Vec<u64>,
        fail_at: usize,
    }

    static MOCK: Mutex<Mock> = Mutex::new(Mock {
        rows: Vec::new(),
        removed: Vec::new(),
        fail_at: 0,
    });

    unsafe extern "C" fn log(_: *mut c_void, _: i32, _: abi::StrView) {}
    unsafe extern "C" fn invoke(_: *mut c_void, _: u64, _: *mut abi::NativeCtx) -> i32 {
        0
    }
    unsafe extern "C" fn query(_: *mut c_void, _: abi::StrView, _: *mut i32) -> i32 {
        0
    }
    fn api() -> abi::Api {
        abi::Api {
            ctx: 0,
            log,
            invoke,
            query,
        }
    }

    unsafe extern "C" fn submenu(
        _: *const c_char,
        _: *const c_char,
        _: *const c_char,
        out: *mut u64,
    ) -> i32 {
        unsafe {
            *out = 100;
        }
        0
    }
    unsafe extern "C" fn remove(id: u64) -> i32 {
        MOCK.lock().unwrap().removed.push(id);
        0
    }
    unsafe fn add(
        label: *const c_char,
        initial: i32,
        callback: Option<Callback>,
        user: *mut c_void,
        out: *mut u64,
    ) -> i32 {
        assert!(callback.is_some());
        let mut mock = MOCK.lock().unwrap();
        if mock.fail_at == mock.rows.len() + 1 {
            return 7;
        }
        let label = unsafe { CStr::from_ptr(label) }
            .to_string_lossy()
            .into_owned();
        mock.rows.push((label, initial, user as usize));
        unsafe {
            *out = mock.rows.len() as u64;
        }
        0
    }
    unsafe extern "C" fn toggle(
        _: *const c_char,
        label: *const c_char,
        _: *const c_char,
        initial: i32,
        callback: Option<Callback>,
        user: *mut c_void,
        out: *mut u64,
    ) -> i32 {
        unsafe { add(label, initial, callback, user, out) }
    }
    unsafe extern "C" fn integer(
        _: *const c_char,
        label: *const c_char,
        _: *const c_char,
        initial: i32,
        min: i32,
        max: i32,
        step: i32,
        callback: Option<Callback>,
        user: *mut c_void,
        out: *mut u64,
    ) -> i32 {
        assert_eq!((min, max, step), (1, 254, 1));
        unsafe { add(label, initial, callback, user, out) }
    }
    fn extension() -> Extension {
        Extension {
            header: Header {
                size: std::mem::size_of::<Extension>() as u32,
                major: 1,
                minor: 2,
            },
            submenu: Some(submenu),
            unregister_submenu: Some(remove),
            action: None,
            toggle: Some(toggle),
            unregister_item: Some(remove),
            set_toggle: None,
            is_open: None,
            integer: Some(integer),
        }
    }

    #[test]
    fn registration_changes_rollback_and_stale_callbacks() {
        start();
        let ext = extension();
        let mut config = Config::default();
        let attachment = unsafe { register(&ext.header, 0, &config, api()) }.unwrap();
        let rows = MOCK.lock().unwrap().rows.clone();
        assert_eq!(
            rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
            [
                "Hotkey VK",
                "Hold to pee",
                "Walk to cancel",
                "Force anywhere",
                "Jason only",
                "NPC reactions",
                "Police wanted"
            ]
        );
        assert_eq!(
            rows.iter().map(|r| r.1).collect::<Vec<_>>(),
            [78, 0, 1, 0, 1, 1, 1]
        );
        unsafe {
            crate::on_key(std::ptr::null_mut(), 78, 1, 0);
        }
        unsafe {
            changed(rows[0].2 as *mut c_void, 123);
            changed(rows[1].2 as *mut c_void, 1);
            changed(rows[2].2 as *mut c_void, 0);
            changed(rows[3].2 as *mut c_void, 1);
            changed(rows[4].2 as *mut c_void, 0);
            changed(rows[5].2 as *mut c_void, 0);
            changed(rows[6].2 as *mut c_void, 0);
        }
        assert!(apply(&mut config));
        assert_eq!(
            config,
            Config {
                hotkey: 123,
                hold: true,
                walk: false,
                anywhere: true,
                jason_only: false,
                reactions: false,
                wanted: false
            }
        );
        let keys = crate::KEYS.lock().unwrap();
        assert_eq!(keys.hotkey, 123);
        assert!(!keys.down && !keys.pressed);
        drop(keys);
        unsafe {
            changed(rows[0].2 as *mut c_void, 255);
        }
        assert!(!apply(&mut config));
        rollback(&attachment, api());
        assert_eq!(MOCK.lock().unwrap().removed, [7, 6, 5, 4, 3, 2, 1, 100]);
        stop(api());
        start();
        unsafe {
            changed(rows[1].2 as *mut c_void, 0);
        }
        assert!(!apply(&mut config));

        *MOCK.lock().unwrap() = Mock {
            fail_at: 4,
            ..Mock::default()
        };
        assert!(unsafe { register(&ext.header, 0, &config, api()) }.is_err());
        assert_eq!(MOCK.lock().unwrap().removed, [3, 2, 1, 100]);
        let mut old = extension();
        old.header.size -= 1;
        assert!(unsafe { register(&old.header, 0, &config, api()) }.is_err());
        stop(api());
    }
}

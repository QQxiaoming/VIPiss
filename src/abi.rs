use std::ffi::c_void;
use std::mem::{offset_of, size_of};

pub const OK: i32 = 0;
pub const INVALID: i32 = 1;
pub const ABI_MISMATCH: i32 = 2;
pub const NOT_SUPPORTED: i32 = 3;
pub const ALREADY: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrView {
    data: *const u8,
    len: usize,
}

impl StrView {
    pub fn new(s: &str) -> Self {
        Self {
            data: s.as_ptr(),
            len: s.len(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Handle {
    pub id: u32,
    pub generation: u32,
}

pub type Opaque = unsafe extern "C" fn();
type Tick = unsafe extern "C" fn(*mut c_void, f64);
type Key = unsafe extern "C" fn(*mut c_void, u32, i32, u32);
pub type Log = unsafe extern "C" fn(*mut c_void, i32, StrView);
pub type Invoke = unsafe extern "C" fn(*mut c_void, u64, *mut NativeCtx) -> i32;
pub type Unregister = unsafe extern "C" fn(*mut c_void, Handle) -> i32;

#[repr(C)]
pub struct Host {
    pub size: u32,
    pub major: u16,
    pub minor: u16,
    pub ctx: *mut c_void,
    pub log: Option<Log>,
    pub register_tick:
        Option<unsafe extern "C" fn(*mut c_void, Option<Tick>, *mut c_void, *mut Handle) -> i32>,
    pub unregister_tick: Option<Unregister>,
    pub query: Option<unsafe extern "C" fn(*mut c_void, StrView, *mut i32) -> i32>,
    pub register_ui: Option<Opaque>,
    pub unregister_ui: Option<Opaque>,
    pub invoke: Option<Invoke>,
    pub invoke_interface: Option<Opaque>,
    pub resolve_native: Option<Opaque>,
    pub is_menu_open: Option<Opaque>,
    pub target_image: Option<Opaque>,
    pub subscribe_event: Option<Opaque>,
    pub unsubscribe_event: Option<Opaque>,
    pub emit_event: Option<Opaque>,
    pub register_script: Option<Opaque>,
    pub unregister_script: Option<Opaque>,
    pub script_wait: Option<Opaque>,
    pub register_hud: Option<Opaque>,
    pub unregister_hud: Option<Opaque>,
    pub register_key:
        Option<unsafe extern "C" fn(*mut c_void, Option<Key>, *mut c_void, *mut Handle) -> i32>,
    pub unregister_key: Option<Unregister>,
}

#[repr(C)]
pub struct PluginInfo {
    pub size: u32,
    pub major: u16,
    pub minor: u16,
    pub name: StrView,
    pub version: StrView,
    pub author: StrView,
}

#[repr(C)]
pub struct NativeCtx {
    pub(crate) size: u32,
    pub(crate) arg_count: u32,
    pub(crate) return_count: u32,
    pub(crate) flags: u32,
    pub(crate) args: [u64; 32],
    pub(crate) returns: [u64; 4],
}

#[derive(Clone, Copy)]
pub struct Api {
    pub ctx: usize,
    pub log: Log,
    pub invoke: Invoke,
    pub query: unsafe extern "C" fn(*mut c_void, StrView, *mut i32) -> i32,
}

impl Api {
    pub fn log(self, level: i32, text: &str) {
        unsafe { (self.log)(self.ctx as *mut c_void, level, StrView::new(text)) }
    }

    pub fn capability(self, name: &str) -> Result<bool, i32> {
        let mut present = 0;
        let status =
            unsafe { (self.query)(self.ctx as *mut c_void, StrView::new(name), &mut present) };
        if status != OK {
            Err(status)
        } else {
            Ok(present != 0)
        }
    }

    pub fn call(self, hash: u64, args: &[u64], expected: u32) -> Result<[u64; 4], String> {
        if args.len() > 32 {
            return Err(format!("native {hash:016X}: too many arguments"));
        }
        let mut ctx = NativeCtx {
            size: size_of::<NativeCtx>() as u32,
            arg_count: args.len() as u32,
            return_count: 0,
            flags: 0,
            args: [0; 32],
            returns: [0; 4],
        };
        ctx.args[..args.len()].copy_from_slice(args);
        let status = unsafe { (self.invoke)(self.ctx as *mut c_void, hash, &mut ctx) };
        if status != OK {
            return Err(format!("native {hash:016X} failed: VISE status {status}"));
        }
        if ctx.return_count < expected || ctx.return_count > 4 {
            return Err(format!(
                "native {hash:016X} returned {} cells, expected at least {expected}",
                ctx.return_count
            ));
        }
        Ok(ctx.returns)
    }
}

const _: () = {
    assert!(offset_of!(Host, invoke) == 64);
    assert!(offset_of!(Host, register_key) == 168);
    assert!(size_of::<Host>() == 184);
    assert!(size_of::<NativeCtx>() == 304);
};

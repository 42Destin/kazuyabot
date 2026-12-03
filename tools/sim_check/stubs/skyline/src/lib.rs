pub use skyline_macros::hook;
pub mod hooks { pub enum Region { Text, Rodata } pub unsafe fn getRegionAddress(_r: Region) -> *mut u8 { std::ptr::null_mut() }
  pub unsafe fn A64HookFunction(_s: *const crate::libc::c_void, _r: *const crate::libc::c_void, _o: *mut *mut crate::libc::c_void) {} }
pub mod libc { pub type c_void = std::ffi::c_void; }
pub mod error { pub fn show_error(_code: u32, _m: &str, _d: &str) {} }
pub mod nn {
  pub mod diag { pub unsafe fn GetSymbolName(_n: *mut u8, _s: u64, _a: u64) -> *mut u32 { std::ptr::null_mut() } }
  pub mod ro { pub unsafe fn LookupSymbol(_o: *mut usize, _n: *const u8) -> u32 { 0 } }
  pub mod os { pub struct ThreadType; pub unsafe fn GetCurrentThread() -> *mut ThreadType { std::ptr::null_mut() }
    pub unsafe fn GetSystemTick() -> u64 { 0 }
    pub unsafe fn GetThreadNamePointer(_t: *const ThreadType) -> *mut u8 { std::ptr::null_mut() } }
}
#[macro_export] macro_rules! call_original { ($($t:tt)*) => { let _ = ($($t)*); } }
#[macro_export] macro_rules! install_hooks { ($($t:tt)*) => {} }

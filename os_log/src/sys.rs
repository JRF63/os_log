use std::ffi::{c_char, c_void};

// https://doc.rust-lang.org/nomicon/ffi.html#representing-opaque-structs
#[repr(C)]
pub struct os_log_s {
    _data: (),
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[test]
fn test_opaque_zst() {
    assert_eq!(std::mem::size_of::<os_log_s>(), 0);
}

pub type os_log_t = *mut os_log_s;
pub type os_log_type_t = u8;

#[repr(C)]
pub struct mach_header {
    magic: u32,
    cputype: i32,
    cpusubtype: i32,
    filetype: u32,
    ncmds: u32,
    sizeofcmds: u32,
    flags: u32,
}

unsafe extern "C" {
    // TODO: Should os_log_create and os_release be included here?
    pub unsafe fn os_log_create(subsystem: *const c_char, category: *const c_char) -> os_log_t;
    pub unsafe fn os_release(object: *mut c_void);

    pub unsafe fn os_log_type_enabled(oslog: os_log_t, typ: u8) -> bool;

    pub unsafe fn _os_log_impl(
        dso: *mut c_void,
        log: os_log_t,
        typ: os_log_type_t,
        format: *const c_char,
        buf: *mut u8,
        size: u32,
    );
    pub unsafe fn _os_log_error_impl(
        dso: *mut c_void,
        log: os_log_t,
        typ: os_log_type_t,
        format: *const c_char,
        buf: *mut u8,
        size: u32,
    );

    pub unsafe static mut __dso_handle: mach_header;
}

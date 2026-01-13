#![allow(non_camel_case_types)]

mod aligned_array;
mod sys;

pub use aligned_array::AlignedArray;
pub use sys::{
    __dso_handle, _os_log_error_impl, _os_log_impl, mach_header, os_log_create, os_log_t,
    os_log_type_enabled, os_log_type_t, os_release,
};

pub const OS_LOG_TYPE_DEFAULT: u8 = 0x00;
// pub const OS_LOG_TYPE_INFO: u8 = 0x01;
// pub const OS_LOG_TYPE_DEBUG: u8 = 0x02;
pub const OS_LOG_TYPE_ERROR: u8 = 0x10;
// pub const OS_LOG_TYPE_FAULT: u8 = 0x11;

#[macro_export]
macro_rules! os_log_call_with_format {
    ($fun:expr, $log:expr, $typ:expr, $fmt:tt $(, $arg:expr)*) => {
        if $crate::os_log_type_enabled($log, $typ) {
            const FMT_STR_BYTES: &[u8] = concat!($fmt, "\0").as_bytes();

            #[unsafe(link_section = "__TEXT,__oslogstring,cstring_literals")]
            static OS_FMT_STR: [u8; FMT_STR_BYTES.len()] =
                unsafe { *(FMT_STR_BYTES.as_ptr() as *const [u8; FMT_STR_BYTES.len()]) };

            const BUFFER_SIZE: usize = $crate::os_log_format_buffer_size!($fmt $(,$arg)*);
            let mut os_fmt_buf = $crate::AlignedArray::<BUFFER_SIZE>::new();
            $crate::os_log_format!(os_fmt_buf, $fmt $(,$arg)*);

            $fun(
                &raw mut $crate::__dso_handle as *mut c_void,
                $log,
                $typ,
                OS_FMT_STR.as_ptr() as *const std::ffi::c_char,
                os_fmt_buf.as_mut_ptr() as *mut u8,
                os_fmt_buf.len() as u32,
            );
        }
    };
}

#[macro_export]
macro_rules! os_log {
    ($log:expr, $fmt:tt $(, $arg:expr)*) => {
        $crate::os_log_call_with_format!(
            $crate::_os_log_impl,
            $log,
            $crate::OS_LOG_TYPE_DEFAULT,
            $fmt
            $(,$arg)*
        );
    };
}

#[macro_export]
macro_rules! os_log_error {
    ($log:expr, $fmt:tt $(, $arg:expr)*) => {
        $crate::os_log_call_with_format!(
            $crate::_os_log_error_impl,
            $log,
            $crate::OS_LOG_TYPE_ERROR,
            $fmt
            $(,$arg)*
        );
    };
}

#[macro_export]
macro_rules! os_log_format_buffer_size {
    ("%{public}s", $str_arg:expr) => {
        12
    };
    ("%{public}s: %{darwin.errno}d", $str_arg:expr, $errno_arg:expr) => {
        18
    };
    ($fmt:tt $(, $arg:expr)*) => {
        compile_error!("os_log_format_buffer_size doesn't handle these arguments yet")
    };
}

#[macro_export]
macro_rules! os_log_format {
    ($os_fmt_buf:expr, "%{public}s", $str_arg:expr) => {
        $os_fmt_buf[0] = 0x02;
        $os_fmt_buf[1] = 0x01;
        $os_fmt_buf[2] = 0x22;
        $os_fmt_buf[3] = 0x08;

        let target = &raw mut $os_fmt_buf[4] as *mut *const std::ffi::c_char;
        target.write_unaligned($str_arg);
    };
    ($os_fmt_buf:expr, "%{public}s: %{darwin.errno}d", $str_arg:expr, $errno_arg:expr) => {
        $os_fmt_buf[0] = 0x02;
        $os_fmt_buf[1] = 0x02;
        $os_fmt_buf[2] = 0x22;
        $os_fmt_buf[3] = 0x08;

        let target = &raw mut $os_fmt_buf[4] as *mut *const std::ffi::c_char;
        target.write_unaligned($str_arg);

        $os_fmt_buf[12] = 0x00;
        $os_fmt_buf[13] = 0x04;

        let target = &raw mut $os_fmt_buf[14] as *mut i32;
        target.write_unaligned($errno_arg);
    };
    ($os_fmt_buf:expr, $fmt:tt $(, $arg:expr)*) => {
        compile_error!("os_log_format doesn't handle these arguments yet")
    };
}

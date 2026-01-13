use os_log::{os_log, os_log_create, os_log_error, os_log_t, os_release};

use std::ffi::{CStr, c_int, c_void};

pub struct Logger {
    inner: os_log_t,
}

impl Drop for Logger {
    fn drop(&mut self) {
        unsafe {
            os_release(self.inner as *mut c_void);
        }
    }
}

impl Logger {
    pub fn new(subsystem: &CStr, category: &CStr) -> Self {
        // Always succeeds
        let inner = unsafe { os_log_create(subsystem.as_ptr(), category.as_ptr()) };

        Logger { inner }
    }

    pub fn log(&mut self, message: &CStr) {
        unsafe {
            os_log!(self.inner, "%{public}s", message.as_ptr());
        }
    }

    pub fn error(&mut self, message: &CStr) {
        unsafe {
            os_log_error!(self.inner, "%{public}s", message.as_ptr());
        }
    }

    pub fn error_with_errno(&mut self, message: &CStr, errno: c_int) {
        unsafe {
            os_log_error!(
                self.inner,
                "%{public}s: %{darwin.errno}d",
                message.as_ptr(),
                errno
            );
        }
    }
}

#[test]
fn test_logging_error_with_errno() {
    let mut logger = Logger::new(c"awdldisabler.app", c"daemon");
    logger.error_with_errno(c"This is a test", 13);
}

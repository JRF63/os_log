use proc_macro2::Literal;
use quote::quote;

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::{
    ffi::CStr,
    ptr::NonNull,
    sync::{
        LazyLock,
        atomic::{AtomicU64, Ordering},
    },
};

pub fn unique_format_string_name() -> proc_macro2::TokenStream {
    #[cfg(not(feature = "globally_unique_log_string"))]
    return string_name_static_atomic_impl();

    #[cfg(feature = "globally_unique_log_string")]
    return string_name_shm_impl();
}

#[cfg(not(feature = "globally_unique_log_string"))]
fn string_name_static_atomic_impl() -> proc_macro2::TokenStream {
    static LOG_NAME_COUNTER: AtomicU64 = AtomicU64::new(0);

    let counter = LOG_NAME_COUNTER.fetch_add(1, Ordering::AcqRel);

    let s = format!("LOS_LOG{}", counter);
    let lit_str = Literal::string(&s);

    quote! {
        #lit_str
    }
}

// Create or open a shared memory that will be reinterpreted as an AtomicU64
#[cfg(feature = "globally_unique_log_string")]
fn map_os_log_shared_memory() -> NonNull<AtomicU64> {
    const SHM_NAME: &CStr = c"/os_log_macros_shm";
    const MEMORY_SIZE: usize = std::mem::size_of::<AtomicU64>();

    unsafe {
        let shm_fd = match libc::shm_open(SHM_NAME.as_ptr(), libc::O_RDWR) {
            -1 => {
                // We handle ENOENT below. Everything else is an unhandled error.
                match *libc::__error() {
                    libc::ENOENT => (),
                    errno => panic!("shm_open error: {}", errno),
                }

                // ENOENT means it's not yet created so we create a new one
                let shm_fd = match libc::shm_open(
                    SHM_NAME.as_ptr(),
                    libc::O_RDWR | libc::O_CREAT | libc::O_EXCL,
                ) {
                    -1 => {
                        match *libc::__error() {
                            libc::EEXIST => {
                                // Raced with another process while trying to create the shared
                                // memory. Try to open with just `O_RDWR`.
                                let raw_fd = libc::shm_open(SHM_NAME.as_ptr(), libc::O_RDWR);
                                if raw_fd == -1 {
                                    panic!(
                                        "shm_open error after shared memory creation race: {}",
                                        *libc::__error()
                                    );
                                } else {
                                    OwnedFd::from_raw_fd(raw_fd)
                                }
                            }
                            errno => panic!(
                                "shm_open error when creating a new shared memory object: {}",
                                errno
                            ),
                        }
                    }
                    raw_fd => {
                        // Wrap the raw file descriptor for RAII
                        // SAFETY: fd != -1 from the checks above
                        OwnedFd::from_raw_fd(raw_fd)
                    }
                };

                // Set the size of the shared memory
                if libc::ftruncate(shm_fd.as_raw_fd(), MEMORY_SIZE as i64) != 0 {
                    panic!("ftruncate failed: {}", *libc::__error());
                }

                shm_fd
            }
            raw_fd => OwnedFd::from_raw_fd(raw_fd),
        };

        // This is purposely not `munmap`ed after this and persists until the proc-macro terminates
        let mmap_ptr = libc::mmap(
            std::ptr::null_mut(), // Let the OS choose the address
            MEMORY_SIZE,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED, // Make this available to other processes
            shm_fd.as_raw_fd(),
            0,
        );

        // Close the fd. This is safe to do even though `mmap_ptr` is still in use.
        std::mem::drop(shm_fd);

        if mmap_ptr == libc::MAP_FAILED {
            panic!("mmap failed: {}", *libc::__error());
        }
        if mmap_ptr.align_offset(std::mem::align_of::<AtomicU64>()) != 0 {
            panic!("mmap pointer is not properly aligned");
        }
        match NonNull::new(mmap_ptr as *mut AtomicU64) {
            Some(p) => p,
            None => panic!("mmap returned a null pointer"),
        }
    }
}

// Emulates C's global __COUNTER__ via shared memory
#[cfg(feature = "globally_unique_log_string")]
fn string_name_shm_impl() -> proc_macro2::TokenStream {
    static LOG_NAME_COUNTER: LazyLock<&AtomicU64> =
        LazyLock::new(|| unsafe { map_os_log_shared_memory().as_ref() });

    let counter = LOG_NAME_COUNTER.fetch_add(1, Ordering::AcqRel);

    let s = format!("LOS_LOG{}", counter);
    let lit_str = Literal::string(&s);

    quote! {
        #lit_str
    }
}

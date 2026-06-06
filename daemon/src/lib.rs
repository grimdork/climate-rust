use std::sync::mpsc;
use std::thread;

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "dragonfly"
)))]
compile_error!("climate-daemon currently only supports Unix-like systems");

pub fn break_channel() -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        unsafe {
            wait_for_signal_ffi();
        }
        // Erase the ^C echo
        use std::io::Write;
        let _ = write!(std::io::stdout(), "\x08\x08");
        let _ = tx.send(());
    });

    rx
}

pub fn degrade_to_user(uname: &str) -> Result<(), String> {
    unsafe { degrade_to_user_ffi(uname) }
}

// ── Platform-specific FFI ────────────────────────────────────────────────────

#[cfg(target_os = "linux")]
mod platform {
    use std::ffi::CString;

    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    const SIG_BLOCK: i32 = 0;

    /// glibc sigset_t is 128 bytes. Use u64 array for correct alignment.
    type SigSet = [u64; 16];

    unsafe extern "C" {
        fn sigemptyset(set: *mut u64) -> i32;
        fn sigaddset(set: *mut u64, signum: i32) -> i32;
        fn sigwaitinfo(set: *const u64, info: *mut std::ffi::c_void) -> i32;
        fn pthread_sigmask(how: i32, set: *const u64, oldset: *mut u64) -> i32;
    }

    #[repr(C)]
    struct passwd {
        pw_name: *mut i8,
        pw_passwd: *mut i8,
        pw_uid: u32,
        pw_gid: u32,
        pw_gecos: *mut i8,
        pw_dir: *mut i8,
        pw_shell: *mut i8,
    }

    unsafe extern "C" {
        fn getpwnam_r(
            name: *const i8,
            pwd: *mut passwd,
            buf: *mut i8,
            buflen: usize,
            result: *mut *mut passwd,
        ) -> i32;
        fn geteuid() -> u32;
        fn setgid(gid: u32) -> i32;
        fn setuid(uid: u32) -> i32;
    }

    pub unsafe fn wait_for_signal() {
        let mut set = SigSet::default();
        unsafe {
            sigemptyset(set.as_mut_ptr());
            sigaddset(set.as_mut_ptr(), SIGINT);
            sigaddset(set.as_mut_ptr(), SIGTERM);
            pthread_sigmask(SIG_BLOCK, set.as_ptr(), std::ptr::null_mut());
        }
        let mut info: [u8; 128] = unsafe { std::mem::zeroed() };
        unsafe {
            sigwaitinfo(set.as_ptr(), &mut info as *mut _ as *mut std::ffi::c_void);
        }
    }

    pub unsafe fn degrade_to_user(uname: &str) -> Result<(), String> {
        if unsafe { geteuid() } != 0 {
            return Err("not running as root".into());
        }

        let cuser = CString::new(uname).map_err(|_| "invalid username".to_string())?;
        let mut pwd: passwd = unsafe { std::mem::zeroed() };
        let mut buf = vec![0u8; 4096];
        let mut result: *mut passwd = std::ptr::null_mut();

        let ret = unsafe {
            getpwnam_r(
                cuser.as_ptr(),
                &mut pwd,
                buf.as_mut_ptr() as *mut i8,
                buf.len(),
                &mut result,
            )
        };
        if ret != 0 || result.is_null() {
            return Err(format!("user '{uname}' not found"));
        }

        if unsafe { setgid(pwd.pw_gid) } != 0 {
            return Err("setgid failed".into());
        }
        if unsafe { setuid(pwd.pw_uid) } != 0 {
            return Err("setuid failed".into());
        }

        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::CString;

    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    const SIG_BLOCK: i32 = 0;

    // Darwin sigset_t is __uint32_t (4 bytes).
    unsafe extern "C" {
        fn sigemptyset(set: *mut u32) -> i32;
        fn sigaddset(set: *mut u32, signum: i32) -> i32;
        fn sigwait(set: *const u32, sig: *mut i32) -> i32;
        fn pthread_sigmask(how: i32, set: *const u32, oldset: *mut u32) -> i32;
    }

    #[repr(C)]
    struct passwd {
        pw_name: *mut i8,
        pw_passwd: *mut i8,
        pw_uid: u32,
        pw_gid: u32,
        pw_gecos: *mut i8,
        pw_dir: *mut i8,
        pw_shell: *mut i8,
    }

    unsafe extern "C" {
        fn getpwnam_r(
            name: *const i8,
            pwd: *mut passwd,
            buf: *mut i8,
            buflen: usize,
            result: *mut *mut passwd,
        ) -> i32;
        fn geteuid() -> u32;
        fn setgid(gid: u32) -> i32;
        fn setuid(uid: u32) -> i32;
    }

    pub unsafe fn wait_for_signal() {
        let mut set: u32 = unsafe { std::mem::zeroed() };
        unsafe {
            sigemptyset(&mut set);
            sigaddset(&mut set, SIGINT);
            sigaddset(&mut set, SIGTERM);
            pthread_sigmask(SIG_BLOCK, &set, std::ptr::null_mut());
        }
        let mut sig: i32 = 0;
        unsafe {
            sigwait(&set, &mut sig);
        }
    }

    pub unsafe fn degrade_to_user(uname: &str) -> Result<(), String> {
        if unsafe { geteuid() } != 0 {
            return Err("not running as root".into());
        }

        let cuser = CString::new(uname).map_err(|_| "invalid username".to_string())?;
        let mut pwd: passwd = unsafe { std::mem::zeroed() };
        let mut buf = vec![0u8; 4096];
        let mut result: *mut passwd = std::ptr::null_mut();

        let ret = unsafe {
            getpwnam_r(
                cuser.as_ptr(),
                &mut pwd,
                buf.as_mut_ptr() as *mut i8,
                buf.len(),
                &mut result,
            )
        };
        if ret != 0 || result.is_null() {
            return Err(format!("user '{uname}' not found"));
        }

        if unsafe { setgid(pwd.pw_gid) } != 0 {
            return Err("setgid failed".into());
        }
        if unsafe { setuid(pwd.pw_uid) } != 0 {
            return Err("setuid failed".into());
        }

        Ok(())
    }
}

unsafe fn wait_for_signal_ffi() {
    unsafe { platform::wait_for_signal() }
}

unsafe fn degrade_to_user_ffi(uname: &str) -> Result<(), String> {
    unsafe { platform::degrade_to_user(uname) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_break_channel_creation() {
        let rx = break_channel();
        assert!(!rx.try_recv().is_ok());
    }

    #[test]
    fn test_degrade_to_user_not_root() {
        // Running as non-root should always return the "not root" error
        let err = degrade_to_user("nobody").unwrap_err();
        assert!(err.contains("root"), "expected root-related error, got: {err}");
    }

    #[test]
    fn test_degrade_to_user_invalid_name() {
        let err = degrade_to_user("\0invalid").unwrap_err();
        assert!(!err.is_empty());
    }
}

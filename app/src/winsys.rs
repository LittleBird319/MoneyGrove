//! A few things only Windows does: locking a remembered password to this Windows account (exactly as the
//! C# Money Grove does, so either can read it), and opening a page or file in its usual program.

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptProtectData, CryptUnprotectData},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    };

    fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        // SAFETY: Windows gave us this many bytes, which we copy and then free.
        unsafe {
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData.cast());
            v
        }
    }

    pub fn lock(plain: &[u8], entropy: &[u8]) -> Option<Vec<u8>> {
        let (input, extra) = (blob(plain), blob(entropy));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: valid buffers for the call.
        let ok = unsafe { CryptProtectData(&input, std::ptr::null(), &extra, std::ptr::null(), std::ptr::null(), 0, &mut out) } != 0;
        ok.then(|| take(out))
    }

    pub fn unlock(locked: &[u8], entropy: &[u8]) -> Option<Vec<u8>> {
        let (input, extra) = (blob(locked), blob(entropy));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: valid buffers for the call.
        let ok = unsafe { CryptUnprotectData(&input, std::ptr::null_mut(), &extra, std::ptr::null(), std::ptr::null(), 0, &mut out) } != 0;
        ok.then(|| take(out))
    }

    pub fn open(target: &str) {
        let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: null-terminated strings that live through the call.
        unsafe {
            ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), wide.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn lock(plain: &[u8], _: &[u8]) -> Option<Vec<u8>> {
        Some(plain.to_vec())
    }
    pub fn unlock(locked: &[u8], _: &[u8]) -> Option<Vec<u8>> {
        Some(locked.to_vec())
    }
    pub fn open(_: &str) {}
}

pub use imp::open;

const ENTROPY: &[u8] = b"Money Grove";

/// A password locked to this Windows account, in base64, as the C# Money Grove keeps it.
pub fn protect(password: &str) -> Option<String> {
    use base64::Engine;
    imp::lock(password.as_bytes(), ENTROPY).map(|b| base64::engine::general_purpose::STANDARD.encode(b))
}

pub fn unprotect(stored: &str) -> Option<String> {
    use base64::Engine;
    let b = base64::engine::general_purpose::STANDARD.decode(stored).ok()?;
    imp::unlock(&b, ENTROPY).and_then(|p| String::from_utf8(p).ok())
}

/// Puts a label just before its field in the order Windows keeps a window's controls in. Screen readers
/// name a field by the label just before it in that order. (wxWidgets' "move before in tab order" only
/// changes its own Tab list, not this.)
#[cfg(windows)]
pub fn label_before(label: *mut std::ffi::c_void, field: *mut std::ffi::c_void) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GW_HWNDPREV, GetWindow, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SetWindowPos};
    if label.is_null() || field.is_null() {
        return;
    }
    // SAFETY: both are live child windows of the same form; this only changes their order.
    unsafe {
        let prev = GetWindow(field, GW_HWNDPREV);
        if prev == label {
            return;
        }
        let after = if prev.is_null() { HWND_TOP } else { prev };
        SetWindowPos(label, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
}

#[cfg(not(windows))]
pub fn label_before(_label: *mut std::ffi::c_void, _field: *mut std::ffi::c_void) {}

/// Puts the keyboard focus on a control once its form is on screen. Setting focus before a form is shown
/// can be lost if Windows activates the form a moment later, leaving the screen reader nowhere until
/// you click. Tries a few times while the form is still appearing.
#[cfg(windows)]
pub fn focus_when_shown(ctrl: *mut std::ffi::c_void) {
    if ctrl.is_null() {
        return;
    }
    // A Windows timer, not wx's idle time: it fires every 15 ms even while a form is still being put on
    // screen, so the focus lands as soon as the form shows. It gives up after about three seconds.
    use windows_sys::Win32::UI::WindowsAndMessaging::SetTimer;
    FOCUS_WAIT.with(|f| f.set(Some((ctrl as usize, 200))));
    // SAFETY: a thread timer with no window; the callback only touches window handles it checks first.
    let id = unsafe { SetTimer(std::ptr::null_mut(), 0, 15, Some(focus_tick)) };
    FOCUS_TIMER.with(|t| {
        let old = t.replace(id);
        if old != 0 && old != id {
            // SAFETY: a timer this thread made.
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::KillTimer(std::ptr::null_mut(), old) };
        }
    });
}

#[cfg(windows)]
thread_local! {
    static FOCUS_WAIT: std::cell::Cell<Option<(usize, u32)>> = const { std::cell::Cell::new(None) };
    static FOCUS_TIMER: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(windows)]
unsafe extern "system" fn focus_tick(_: windows_sys::Win32::Foundation::HWND, _: u32, _: usize, _: u32) {
    use windows_sys::Win32::UI::{
        Input::KeyboardAndMouse::{GetFocus, SetFocus},
        WindowsAndMessaging::{GA_ROOT, GetAncestor, GetForegroundWindow, IsWindow, IsWindowVisible, KillTimer, SetForegroundWindow},
    };
    let stop = || {
        FOCUS_WAIT.with(|f| f.set(None));
        let id = FOCUS_TIMER.with(|t| t.replace(0));
        if id != 0 {
            // SAFETY: a timer this thread made.
            unsafe { KillTimer(std::ptr::null_mut(), id) };
        }
    };
    let Some((ctrl, left)) = FOCUS_WAIT.with(|f| f.get()) else {
        stop();
        return;
    };
    let h = ctrl as *mut std::ffi::c_void;
    // SAFETY: the handle is checked to still be a window before anything else is done with it.
    unsafe {
        if IsWindow(h) == 0 || left == 0 {
            stop();
            return;
        }
        let root = GetAncestor(h, GA_ROOT);
        if IsWindowVisible(root) == 0 {
            FOCUS_WAIT.with(|f| f.set(Some((ctrl, left - 1))));
            return;
        }
        if GetForegroundWindow() != root {
            SetForegroundWindow(root);
        }
        if GetFocus() != h {
            SetFocus(h);
        }
    }
    stop();
}

#[cfg(not(windows))]
pub fn focus_when_shown(_ctrl: *mut std::ffi::c_void) {}

/// Gives a control the name screen readers say for it (Windows' dynamic annotation, through oleacc), when
/// its own text can't say it, such as a Play button that's one of many, or a volume box beside a sound.
#[cfg(windows)]
pub fn set_accessible_name(hwnd: *mut std::ffi::c_void, name: &str) {
    use windows_sys::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows_sys::core::GUID;
    const CLSID_ACC_PROP_SERVICES: GUID = GUID::from_u128(0xb5f8350b_0548_48b1_a6ee_88bd00b4a5e7);
    const IID_IACC_PROP_SERVICES: GUID = GUID::from_u128(0x6e26e776_04f0_495d_80e4_3330352e3169);
    const PROPID_ACC_NAME: GUID = GUID::from_u128(0x608d3df8_8128_4aa7_a428_f55e49267291);
    const OBJID_CLIENT: u32 = 0xFFFF_FFFC;
    type SetHwndPropStr = unsafe extern "system" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, u32, u32, GUID, *const u16) -> i32;
    type Release = unsafe extern "system" fn(*mut std::ffi::c_void) -> u32;
    if hwnd.is_null() {
        return;
    }
    crate::own_voice::remember_name(hwnd, name);
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: a COM object made here and released here; its vtable is IAccPropServices (IUnknown's three
    // methods, then SetPropValue, SetPropServer, ClearProps, SetHwndProp, SetHwndPropStr).
    unsafe {
        let mut obj: *mut std::ffi::c_void = std::ptr::null_mut();
        if CoCreateInstance(&CLSID_ACC_PROP_SERVICES, std::ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_IACC_PROP_SERVICES, &mut obj) != 0 || obj.is_null() {
            return;
        }
        let vtable = *(obj as *const *const usize);
        let set: SetHwndPropStr = std::mem::transmute(*vtable.add(7));
        let release: Release = std::mem::transmute(*vtable.add(2));
        set(obj, hwnd, OBJID_CLIENT, 0, PROPID_ACC_NAME, wide.as_ptr());
        release(obj);
    }
}

#[cfg(not(windows))]
pub fn set_accessible_name(_hwnd: *mut std::ffi::c_void, _name: &str) {}

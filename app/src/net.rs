//! Fetching a file over https, for updates only, with Windows' own WinHTTP: it follows GitHub's redirects
//! and uses the computer's proxy settings. Runs off the main thread; never called unless you ask Money Grove
//! to check for updates (or turned on the check at opening).

/// The whole body of an https address, or why it couldn't be fetched. Up to `limit` bytes.
#[cfg(windows)]
pub fn get(url: &str, agent: &str, limit: usize) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Networking::WinHttp::*;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let rest = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("HTTPS://")).ok_or("not an https address")?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().map_err(|_| "bad port")?),
        None => (host_port, 443u16),
    };
    if host.is_empty() {
        return Err("no host".into());
    }
    let last = || std::io::Error::last_os_error().to_string();
    struct H(*mut core::ffi::c_void);
    impl Drop for H {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: a handle WinHTTP gave us, closed once.
                unsafe { WinHttpCloseHandle(self.0) };
            }
        }
    }
    let (agent, host_w, path_w, verb) = (wide(agent), wide(host), wide(path), wide("GET"));
    // SAFETY: every pointer passed is to a live, null-terminated buffer or a handle checked to be non-null.
    unsafe {
        let session = H(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0));
        if session.0.is_null() {
            return Err(last());
        }
        WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 60_000);
        let connect = H(WinHttpConnect(session.0, host_w.as_ptr(), port, 0));
        if connect.0.is_null() {
            return Err(last());
        }
        let request = H(WinHttpOpenRequest(connect.0, verb.as_ptr(), path_w.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), WINHTTP_FLAG_SECURE));
        if request.0.is_null() {
            return Err(last());
        }
        if WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 {
            return Err(last());
        }
        let mut status: u32 = 0;
        let mut len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut core::ffi::c_void,
            &mut len,
            std::ptr::null_mut(),
        );
        if status != 200 {
            return Err(format!("the server answered {status}{}", if status == 404 { " (not found)" } else { "" }));
        }
        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(request.0, &mut avail) == 0 {
                return Err(last());
            }
            if avail == 0 {
                break;
            }
            let start = body.len();
            body.resize(start + avail as usize, 0);
            let mut read: u32 = 0;
            if WinHttpReadData(request.0, body[start..].as_mut_ptr() as *mut core::ffi::c_void, avail, &mut read) == 0 {
                return Err(last());
            }
            body.truncate(start + read as usize);
            if body.len() > limit {
                return Err("the file is larger than expected".into());
            }
        }
        Ok(body)
    }
}

#[cfg(not(windows))]
pub fn get(_url: &str, _agent: &str, _limit: usize) -> Result<Vec<u8>, String> {
    Err("not on Windows".into())
}

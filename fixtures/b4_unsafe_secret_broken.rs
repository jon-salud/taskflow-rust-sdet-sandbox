// Intentional B4 R3 broken fixture: NEVER copy into production!
// Violations: missing #![forbid(unsafe_code)], undocumented unsafe block,
// derived Debug on credential struct, and unredacted token logging.

#[derive(Debug)]
pub struct AuthCredentials {
    pub tenant: String,
    pub api_token: String,
}

pub fn read_raw_len(ptr: *const u8) -> usize {
    unsafe {
        if ptr.is_null() { 0 } else { 1 }
    }
}

pub fn log_auth(creds: &AuthCredentials) {
    println!("Authenticating with token={}", creds.api_token);
}

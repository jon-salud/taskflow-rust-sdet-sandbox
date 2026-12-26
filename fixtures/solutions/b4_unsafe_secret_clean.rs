#![forbid(unsafe_code)]

use std::fmt;

pub struct AuthCredentials {
    pub tenant: String,
    api_token: String,
}

impl AuthCredentials {
    pub fn new(tenant: impl Into<String>, api_token: impl Into<String>) -> Self {
        Self {
            tenant: tenant.into(),
            api_token: api_token.into(),
        }
    }

    pub fn token_len(&self) -> usize {
        self.api_token.len()
    }
}

impl fmt::Debug for AuthCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthCredentials")
            .field("tenant", &self.tenant)
            .field("api_token", &"[REDACTED]")
            .finish()
    }
}

pub fn log_auth(creds: &AuthCredentials) {
    println!("Authenticating tenant={} token=[REDACTED]", creds.tenant);
}

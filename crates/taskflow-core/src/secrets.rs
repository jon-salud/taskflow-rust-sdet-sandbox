use std::fmt;

use secrecy::{ExposeSecret, SecretString};

use crate::domain::TaskError;

/// Secret bearer token backed by `secrecy::SecretString` with redacted `Debug` output.
///
/// Never derives `Debug` or `Serialize` directly so credentials cannot leak into logs or snapshots.
#[derive(Clone)]
pub struct ApiToken(SecretString);

impl ApiToken {
    /// Wrap a non-empty token string in a zeroizing `SecretString`.
    pub fn new(raw: impl Into<String>) -> Result<Self, TaskError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        Ok(Self(SecretString::from(value)))
    }

    /// Format an HTTP `Authorization` header value strictly at the transport boundary.
    pub fn authorization_header(&self) -> String {
        format!("Bearer {}", self.0.expose_secret())
    }
}

impl fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiToken([REDACTED])")
    }
}

/// Example service credential bundle enforcing redacted `Debug` output for both token and email.
pub struct CredentialBundle {
    pub service_name: String,
    pub operator_email: String,
    pub token: ApiToken,
}

impl fmt::Debug for CredentialBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CredentialBundle")
            .field("service_name", &self.service_name)
            .field("operator_email", &"[REDACTED_EMAIL]")
            .field("token", &self.token)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_formatting_redacts_secrets_and_pii() {
        let token = ApiToken::new("tf_live_placeholder_998877").unwrap();
        let bundle = CredentialBundle {
            service_name: "taskflow-local".into(),
            operator_email: "sdet@example.invalid".into(),
            token,
        };
        let rendered = format!("{bundle:?}");
        assert!(rendered.contains("ApiToken([REDACTED])"));
        assert!(rendered.contains("[REDACTED_EMAIL]"));
        assert!(!rendered.contains("998877"));
        assert!(!rendered.contains("sdet@example.invalid"));
    }
}

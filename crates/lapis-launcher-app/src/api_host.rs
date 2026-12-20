//! Host-side wrapper around the opt-in core localhost HTTP API server.

use lapis_launcher_core::Backend;
use lapis_launcher_core::http_api::{HttpApiServer, start_http_api};

/// Running local API server bound to 127.0.0.1 with its bearer token.
pub struct ApiHost {
    pub port: u16,
    server: HttpApiServer,
}

impl ApiHost {
    /// Starts the local API server on 127.0.0.1 with the supplied port/token.
    pub async fn start(backend: Backend, port: u16, token: String) -> Result<Self, String> {
        let server = start_http_api(backend, port, token)
            .await
            .map_err(|err| err.message)?;
        Ok(Self {
            port: server.port,
            server,
        })
    }

    /// Stops the accept loop.
    pub fn stop(&self) {
        self.server.stop();
    }

    /// Base URL for the bound port.
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }
}

/// Generates a random 64-hex-character bearer token (two UUID v4 values).
pub fn generate_api_token() -> String {
    let a = uuid::Uuid::new_v4().simple().to_string();
    let b = uuid::Uuid::new_v4().simple().to_string();
    format!("{a}{b}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_are_long_and_unique() {
        let a = generate_api_token();
        let b = generate_api_token();
        assert_eq!(a.len(), 64);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}

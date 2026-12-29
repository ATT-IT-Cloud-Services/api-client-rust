use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::{encode_path, HttpTransport};

#[derive(Clone)]
pub struct WireguardResource {
    transport: HttpTransport,
}

impl WireguardResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /wireguard/agent/[action]`.
    pub async fn agent(
        &self,
        action: &str,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/wireguard/agent/{}", encode_path(action));
        self.transport.get(&path, query).await
    }

    /// Generated `POST /wireguard/agent/[action]`.
    pub async fn post_agent(
        &self,
        action: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/wireguard/agent/{}", encode_path(action));
        self.transport.post(&path, body).await
    }
    // </generated-openapi>

}

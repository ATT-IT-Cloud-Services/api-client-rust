use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::HttpTransport;

#[derive(Clone)]
pub struct WellKnownResource {
    transport: HttpTransport,
}

impl WellKnownResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /.well-known/ignite-hoster`.
    pub async fn ignite_hoster(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/.well-known/ignite-hoster", query).await
    }
    // </generated-openapi>

}

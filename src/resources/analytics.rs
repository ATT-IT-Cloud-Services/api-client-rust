use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::HttpTransport;

#[derive(Clone)]
pub struct AnalyticsResource {
    transport: HttpTransport,
}

impl AnalyticsResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `POST /analytics/collect`.
    pub async fn collect(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/analytics/collect", body).await
    }

    /// Generated `GET /analytics/status`.
    pub async fn status(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/analytics/status", query).await
    }
    // </generated-openapi>

}

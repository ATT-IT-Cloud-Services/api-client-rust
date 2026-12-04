use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::{encode_path, HttpTransport};

#[derive(Clone)]
pub struct OperationsResource {
    transport: HttpTransport,
}

impl OperationsResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /operations`.
    pub async fn list(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/operations", query).await
    }

    /// Generated `POST /operations/[taskId]/dismiss`.
    pub async fn dismiss(
        &self,
        task_id: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/operations/{}/dismiss", encode_path(task_id));
        self.transport.post(&path, body).await
    }
    // </generated-openapi>

}

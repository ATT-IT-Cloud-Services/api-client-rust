use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::HttpTransport;

#[derive(Clone)]
pub struct ExtResource {
    transport: HttpTransport,
}

impl ExtResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `DELETE /ext/[...path]`.
    pub async fn remove(
        &self,
        wildcard: &str,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/ext/{}", wildcard.trim_start_matches('/'));
        self.transport.delete(&path, query, body).await
    }

    /// Generated `GET /ext/[...path]`.
    pub async fn find(
        &self,
        wildcard: &str,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/ext/{}", wildcard.trim_start_matches('/'));
        self.transport.get(&path, query).await
    }

    /// Generated `PATCH /ext/[...path]`.
    pub async fn update(
        &self,
        wildcard: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/ext/{}", wildcard.trim_start_matches('/'));
        self.transport.patch(&path, body).await
    }

    /// Generated `POST /ext/[...path]`.
    pub async fn create(
        &self,
        wildcard: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/ext/{}", wildcard.trim_start_matches('/'));
        self.transport.post(&path, body).await
    }

    /// Generated `PUT /ext/[...path]`.
    pub async fn replace(
        &self,
        wildcard: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/ext/{}", wildcard.trim_start_matches('/'));
        self.transport.put(&path, body).await
    }
    // </generated-openapi>

}

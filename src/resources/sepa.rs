use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::{encode_path, HttpTransport};

#[derive(Clone)]
pub struct SepaResource {
    transport: HttpTransport,
}

impl SepaResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /sepa/config`.
    pub async fn config(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/sepa/config", query).await
    }

    /// Generated `GET /sepa/mandates`.
    pub async fn mandates(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/sepa/mandates", query).await
    }

    /// Generated `POST /sepa/mandates`.
    pub async fn post_mandates(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/sepa/mandates", body).await
    }

    /// Generated `GET /sepa/mandates/[id]`.
    pub async fn get_mandates(
        &self,
        id: &str,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/sepa/mandates/{}", encode_path(id));
        self.transport.get(&path, query).await
    }

    /// Generated `POST /sepa/mandates/[id]/revoke`.
    pub async fn mandates_revoke(
        &self,
        id: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/sepa/mandates/{}/revoke", encode_path(id));
        self.transport.post(&path, body).await
    }

    /// Generated `POST /sepa/mandates/preview`.
    pub async fn mandates_preview(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/sepa/mandates/preview", body).await
    }

    /// Generated `POST /sepa/mandates/vop`.
    pub async fn mandates_vop(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/sepa/mandates/vop", body).await
    }
    // </generated-openapi>

}

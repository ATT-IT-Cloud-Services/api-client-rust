use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::{encode_path, HttpTransport};

#[derive(Clone)]
pub struct WebsitesResource {
    transport: HttpTransport,
}

impl WebsitesResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /websites`.
    pub async fn list(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites", query).await
    }

    /// Generated `POST /websites`.
    pub async fn create(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/websites", body).await
    }

    /// Generated `GET /websites/[id]`.
    pub async fn find(
        &self,
        id: &str,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/websites/{}", encode_path(id));
        self.transport.get(&path, query).await
    }

    /// Generated `POST /websites/[id]/publish`.
    pub async fn publish(
        &self,
        id: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/websites/{}/publish", encode_path(id));
        self.transport.post(&path, body).await
    }

    /// Generated `DELETE /websites/ai-credentials`.
    pub async fn delete_ai_credentials(
        &self,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.delete("/websites/ai-credentials", query, body).await
    }

    /// Generated `GET /websites/ai-credentials`.
    pub async fn ai_credentials(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/ai-credentials", query).await
    }

    /// Generated `POST /websites/ai-credentials`.
    pub async fn post_ai_credentials(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/websites/ai-credentials", body).await
    }

    /// Generated `GET /websites/ai-credentials/model`.
    pub async fn ai_credentials_model(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/ai-credentials/model", query).await
    }

    /// Generated `POST /websites/ai-credentials/model`.
    pub async fn post_ai_credentials_model(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/websites/ai-credentials/model", body).await
    }

    /// Generated `DELETE /websites/ai-credentials/models`.
    pub async fn delete_ai_credentials_models(
        &self,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.delete("/websites/ai-credentials/models", query, body).await
    }

    /// Generated `GET /websites/ai-credentials/models`.
    pub async fn ai_credentials_models(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/ai-credentials/models", query).await
    }

    /// Generated `GET /websites/ai-credentials/oauth`.
    pub async fn ai_credentials_oauth(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/ai-credentials/oauth", query).await
    }

    /// Generated `GET /websites/ai-credentials/oauth/callback`.
    pub async fn ai_credentials_oauth_callback(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/ai-credentials/oauth/callback", query).await
    }

    /// Generated `DELETE /websites/attachments`.
    pub async fn delete_attachments(
        &self,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.delete("/websites/attachments", query, body).await
    }

    /// Generated `GET /websites/attachments`.
    pub async fn attachments(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/attachments", query).await
    }

    /// Generated `POST /websites/attachments`.
    pub async fn post_attachments(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/websites/attachments", body).await
    }

    /// Generated `DELETE /websites/databases`.
    pub async fn delete_databases(
        &self,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.delete("/websites/databases", query, body).await
    }

    /// Generated `GET /websites/databases`.
    pub async fn databases(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/databases", query).await
    }

    /// Generated `POST /websites/databases`.
    pub async fn post_databases(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/websites/databases", body).await
    }

    /// Generated `GET /websites/fonts`.
    pub async fn fonts(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/websites/fonts", query).await
    }
    // </generated-openapi>

}

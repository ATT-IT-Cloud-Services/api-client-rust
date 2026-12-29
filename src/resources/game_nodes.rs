use std::collections::HashMap;

use serde_json::Value;

use crate::error::IgniteError;
use crate::transport::{encode_path, HttpTransport};

#[derive(Clone)]
pub struct GameNodesResource {
    transport: HttpTransport,
}

impl GameNodesResource {
    pub(crate) fn new(transport: HttpTransport) -> Self {
        Self { transport }
    }

    // <generated-openapi>
    /// Generated `GET /game-nodes`.
    pub async fn list(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/game-nodes", query).await
    }

    /// Generated `POST /game-nodes`.
    pub async fn create(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/game-nodes", body).await
    }

    /// Generated `DELETE /game-nodes/[id]`.
    pub async fn remove(
        &self,
        id: &str,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/{}", encode_path(id));
        self.transport.delete(&path, query, body).await
    }

    /// Generated `POST /game-nodes/[id]/servers`.
    pub async fn servers(
        &self,
        id: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/{}/servers", encode_path(id));
        self.transport.post(&path, body).await
    }

    /// Generated `DELETE /game-nodes/[id]/servers/[serverId]`.
    pub async fn delete_servers(
        &self,
        id: &str,
        server_id: &str,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/{}/servers/{}", encode_path(id), encode_path(server_id));
        self.transport.delete(&path, query, body).await
    }

    /// Generated `POST /game-nodes/[id]/setup`.
    pub async fn setup(
        &self,
        id: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/{}/setup", encode_path(id));
        self.transport.post(&path, body).await
    }

    /// Generated `GET /game-nodes/agent/[action]`.
    pub async fn agent(
        &self,
        action: &str,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/agent/{}", encode_path(action));
        self.transport.get(&path, query).await
    }

    /// Generated `POST /game-nodes/agent/[action]`.
    pub async fn post_agent(
        &self,
        action: &str,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        let path = format!("/game-nodes/agent/{}", encode_path(action));
        self.transport.post(&path, body).await
    }

    /// Generated `POST /game-nodes/password`.
    pub async fn password(
        &self,
        body: Option<Value>,
    ) -> Result<Value, IgniteError> {
        self.transport.post("/game-nodes/password", body).await
    }

    /// Generated `GET /game-nodes/templates`.
    pub async fn templates(
        &self,
        query: Option<HashMap<String, String>>,
    ) -> Result<Value, IgniteError> {
        self.transport.get("/game-nodes/templates", query).await
    }
    // </generated-openapi>

}

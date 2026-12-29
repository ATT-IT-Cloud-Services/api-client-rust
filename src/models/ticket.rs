use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::common::{ExtraFields, Pagination};

/// Person who changed the status of a ticket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketEventActor {
    pub id: String,
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// One status change of a ticket: who, from what to what, and when.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketEvent {
    pub id: String,
    pub from_status: String,
    pub to_status: String,
    pub created_at: String,
    /// IANA name of the acting person's time zone.
    pub timezone: String,
    pub source: String,
    /// `None` for automatic changes and deleted accounts.
    pub actor: Option<TicketEventActor>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub id: String,
    pub subject: String,
    pub status: String,
    pub priority: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Status changes in chronological order; only in the detail response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<TicketEvent>>,
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketListResponse {
    pub success: bool,
    pub tickets: Vec<Ticket>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<HashMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<Pagination>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketDetailResponse {
    pub success: bool,
    pub ticket: Ticket,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeBaseArticle {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeBaseResponse {
    pub success: bool,
    pub articles: Vec<KnowledgeBaseArticle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTicketRequest {
    pub subject: String,
    pub message: String,
    pub priority: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTicketResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplyTicketRequest {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTicketsResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<Pagination>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalBandwidthUsage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_gb: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalBandwidthResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<TotalBandwidthUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceUpdate {
    pub id: String,
    pub kind: String,
    pub message: String,
    pub created_at: String,
}

/// Planned work or an incident at one of the customer's services.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceNotification {
    pub id: String,
    pub maintenance_id: String,
    pub service_id: String,
    pub service_name: String,
    pub kind: String,
    pub phase: String,
    pub impact: String,
    pub components: Vec<String>,
    pub title: String,
    pub description: Option<String>,
    pub start_date: String,
    /// `None` while the end of an incident is unknown.
    pub end_date: Option<String>,
    pub updates: Vec<MaintenanceUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceNotificationsResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications: Option<Vec<MaintenanceNotification>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSourceCounts {
    #[serde(rename = "SERVICE")]
    pub service: u64,
    #[serde(rename = "POOL")]
    pub pool: u64,
    #[serde(rename = "WALLET")]
    pub wallet: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficSourcesSummary {
    pub wallet_balance_tb: f64,
    pub wallet_used_tb: f64,
    pub service_source_counts: ServiceSourceCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficSourcesResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<TrafficSourcesSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_sources: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyOffersResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<Value>>,
}

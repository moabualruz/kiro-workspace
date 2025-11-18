//! Alerting System
//!
//! Manages alert channels, severity levels, throttling, and delivery for health monitoring.
//! Supports multiple channels: email, Slack, Teams, webhook, and in-app notifications.

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

/// Alert severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AlertSeverity {
    /// Low priority alert
    Low,
    /// Medium priority alert
    Medium,
    /// High priority alert
    High,
    /// Critical alert requiring immediate action
    Critical,
}

impl std::fmt::Display for AlertSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertSeverity::Low => write!(f, "Low"),
            AlertSeverity::Medium => write!(f, "Medium"),
            AlertSeverity::High => write!(f, "High"),
            AlertSeverity::Critical => write!(f, "Critical"),
        }
    }
}

/// Alert channel type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertChannel {
    /// Email notification
    Email,
    /// Slack notification
    Slack,
    /// Microsoft Teams notification
    Teams,
    /// Custom webhook
    Webhook,
    /// In-app notification
    InApp,
}

impl std::fmt::Display for AlertChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertChannel::Email => write!(f, "Email"),
            AlertChannel::Slack => write!(f, "Slack"),
            AlertChannel::Teams => write!(f, "Teams"),
            AlertChannel::Webhook => write!(f, "Webhook"),
            AlertChannel::InApp => write!(f, "In-App"),
        }
    }
}

/// Alert status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertStatus {
    /// Alert is active
    Active,
    /// Alert has been acknowledged
    Acknowledged,
    /// Alert has been resolved
    Resolved,
    /// Alert is muted
    Muted,
}

impl std::fmt::Display for AlertStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertStatus::Active => write!(f, "Active"),
            AlertStatus::Acknowledged => write!(f, "Acknowledged"),
            AlertStatus::Resolved => write!(f, "Resolved"),
            AlertStatus::Muted => write!(f, "Muted"),
        }
    }
}

/// Individual alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    /// Unique alert identifier
    pub alert_id: String,
    /// Alert title
    pub title: String,
    /// Alert description
    pub description: String,
    /// Alert severity
    pub severity: AlertSeverity,
    /// Alert status
    pub status: AlertStatus,
    /// Resource that triggered the alert
    pub resource: String,
    /// Alert creation timestamp
    pub created_at: String,
    /// Alert last updated timestamp
    pub updated_at: String,
    /// Alert acknowledgment timestamp (if acknowledged)
    pub acknowledged_at: Option<String>,
    /// Alert resolution timestamp (if resolved)
    pub resolved_at: Option<String>,
    /// Number of times this alert has been triggered
    pub trigger_count: usize,
    /// Suggested remediation
    pub remediation: String,
}

impl Alert {
    /// Create a new alert
    pub fn new(
        title: String,
        description: String,
        severity: AlertSeverity,
        resource: String,
        remediation: String,
    ) -> Self {
        let now = Local::now().to_rfc3339();
        Alert {
            alert_id: uuid::Uuid::new_v4().to_string(),
            title,
            description,
            severity,
            status: AlertStatus::Active,
            resource,
            created_at: now.clone(),
            updated_at: now,
            acknowledged_at: None,
            resolved_at: None,
            trigger_count: 1,
            remediation,
        }
    }

    /// Acknowledge the alert
    pub fn acknowledge(&mut self) {
        self.status = AlertStatus::Acknowledged;
        self.updated_at = Local::now().to_rfc3339();
        self.acknowledged_at = Some(self.updated_at.clone());
    }

    /// Resolve the alert
    pub fn resolve(&mut self) {
        self.status = AlertStatus::Resolved;
        self.updated_at = Local::now().to_rfc3339();
        self.resolved_at = Some(self.updated_at.clone());
    }

    /// Mute the alert
    pub fn mute(&mut self) {
        self.status = AlertStatus::Muted;
        self.updated_at = Local::now().to_rfc3339();
    }

    /// Increment trigger count
    pub fn increment_trigger_count(&mut self) {
        self.trigger_count += 1;
        self.updated_at = Local::now().to_rfc3339();
    }
}

/// Alert channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelConfig {
    /// Channel type
    pub channel: AlertChannel,
    /// Minimum severity to send alerts
    pub severity_threshold: AlertSeverity,
    /// Channel-specific configuration (e.g., email addresses, webhook URLs)
    pub config: HashMap<String, String>,
    /// Whether channel is enabled
    pub enabled: bool,
}

impl ChannelConfig {
    /// Create a new channel configuration
    pub fn new(channel: AlertChannel, severity_threshold: AlertSeverity, enabled: bool) -> Self {
        ChannelConfig {
            channel,
            severity_threshold,
            config: HashMap::new(),
            enabled,
        }
    }

    /// Add configuration parameter
    pub fn with_config(mut self, key: String, value: String) -> Self {
        self.config.insert(key, value);
        self
    }
}

/// Alert throttling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThrottlingConfig {
    /// Whether throttling is enabled
    pub enabled: bool,
    /// Minimum interval between alerts (in seconds)
    pub min_interval_seconds: u64,
    /// Maximum alerts per hour
    pub max_alerts_per_hour: usize,
}

impl ThrottlingConfig {
    /// Create a new throttling configuration
    pub fn new(enabled: bool, min_interval_seconds: u64, max_alerts_per_hour: usize) -> Self {
        ThrottlingConfig {
            enabled,
            min_interval_seconds,
            max_alerts_per_hour,
        }
    }
}

impl Default for ThrottlingConfig {
    fn default() -> Self {
        ThrottlingConfig {
            enabled: true,
            min_interval_seconds: 300,
            max_alerts_per_hour: 10,
        }
    }
}

/// Alert muting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutingConfig {
    /// Whether muting is enabled
    pub enabled: bool,
    /// Default mute duration in minutes
    pub mute_duration_minutes: u64,
}

impl MutingConfig {
    /// Create a new muting configuration
    pub fn new(enabled: bool, mute_duration_minutes: u64) -> Self {
        MutingConfig {
            enabled,
            mute_duration_minutes,
        }
    }
}

impl Default for MutingConfig {
    fn default() -> Self {
        MutingConfig {
            enabled: true,
            mute_duration_minutes: 60,
        }
    }
}

/// Alert delivery record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertDeliveryRecord {
    /// Alert ID
    pub alert_id: String,
    /// Channel used for delivery
    pub channel: AlertChannel,
    /// Delivery timestamp
    pub delivered_at: String,
    /// Delivery status
    pub status: DeliveryStatus,
    /// Error message if delivery failed
    pub error: Option<String>,
}

/// Delivery status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryStatus {
    /// Successfully delivered
    Delivered,
    /// Delivery failed
    Failed,
    /// Delivery pending
    Pending,
    /// Delivery throttled
    Throttled,
}

impl std::fmt::Display for DeliveryStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeliveryStatus::Delivered => write!(f, "Delivered"),
            DeliveryStatus::Failed => write!(f, "Failed"),
            DeliveryStatus::Pending => write!(f, "Pending"),
            DeliveryStatus::Throttled => write!(f, "Throttled"),
        }
    }
}

/// Alert manager
pub struct AlertManager {
    /// Active alerts
    alerts: HashMap<String, Alert>,
    /// Alert delivery history
    delivery_history: Vec<AlertDeliveryRecord>,
    /// Channel configurations
    channels: Vec<ChannelConfig>,
    /// Throttling configuration
    throttling: ThrottlingConfig,
    /// Muting configuration
    muting: MutingConfig,
    /// Last alert delivery time per resource
    last_delivery_time: HashMap<String, SystemTime>,
    /// Alert count per hour
    alerts_per_hour: HashMap<String, usize>,
}

impl AlertManager {
    /// Create a new alert manager
    pub fn new(
        channels: Vec<ChannelConfig>,
        throttling: ThrottlingConfig,
        muting: MutingConfig,
    ) -> Self {
        AlertManager {
            alerts: HashMap::new(),
            delivery_history: Vec::new(),
            channels,
            throttling,
            muting,
            last_delivery_time: HashMap::new(),
            alerts_per_hour: HashMap::new(),
        }
    }

    /// Create an alert and deliver it
    pub fn create_and_deliver_alert(
        &mut self,
        title: String,
        description: String,
        severity: AlertSeverity,
        resource: String,
        remediation: String,
    ) -> Result<String, String> {
        let alert = Alert::new(title, description, severity, resource.clone(), remediation);
        let alert_id = alert.alert_id.clone();

        // Check throttling
        if self.throttling.enabled {
            if !self.should_deliver(&resource, severity) {
                return Err("Alert throttled".to_string());
            }
        }

        // Deliver to channels
        for channel_config in &self.channels {
            if channel_config.enabled && severity >= channel_config.severity_threshold {
                let delivery_record = self.deliver_to_channel(&alert, channel_config);
                self.delivery_history.push(delivery_record);
            }
        }

        // Store alert
        self.alerts.insert(alert_id.clone(), alert);
        self.last_delivery_time.insert(resource, SystemTime::now());

        Ok(alert_id)
    }

    /// Deliver alert to a specific channel
    fn deliver_to_channel(
        &self,
        alert: &Alert,
        channel_config: &ChannelConfig,
    ) -> AlertDeliveryRecord {
        let status = match channel_config.channel {
            AlertChannel::Email => self.deliver_email(alert, channel_config),
            AlertChannel::Slack => self.deliver_slack(alert, channel_config),
            AlertChannel::Teams => self.deliver_teams(alert, channel_config),
            AlertChannel::Webhook => self.deliver_webhook(alert, channel_config),
            AlertChannel::InApp => self.deliver_in_app(alert, channel_config),
        };

        AlertDeliveryRecord {
            alert_id: alert.alert_id.clone(),
            channel: channel_config.channel,
            delivered_at: Local::now().to_rfc3339(),
            status,
            error: None,
        }
    }

    /// Deliver alert via email
    fn deliver_email(&self, _alert: &Alert, _channel_config: &ChannelConfig) -> DeliveryStatus {
        // In production, would send actual email
        DeliveryStatus::Delivered
    }

    /// Deliver alert via Slack
    fn deliver_slack(&self, _alert: &Alert, _channel_config: &ChannelConfig) -> DeliveryStatus {
        // In production, would send to Slack webhook
        DeliveryStatus::Delivered
    }

    /// Deliver alert via Teams
    fn deliver_teams(&self, _alert: &Alert, _channel_config: &ChannelConfig) -> DeliveryStatus {
        // In production, would send to Teams webhook
        DeliveryStatus::Delivered
    }

    /// Deliver alert via webhook
    fn deliver_webhook(&self, _alert: &Alert, _channel_config: &ChannelConfig) -> DeliveryStatus {
        // In production, would send to custom webhook
        DeliveryStatus::Delivered
    }

    /// Deliver alert in-app
    fn deliver_in_app(&self, _alert: &Alert, _channel_config: &ChannelConfig) -> DeliveryStatus {
        // In production, would store in-app notification
        DeliveryStatus::Delivered
    }

    /// Check if alert should be delivered based on throttling
    fn should_deliver(&self, resource: &str, severity: AlertSeverity) -> bool {
        // Check minimum interval
        if let Some(last_time) = self.last_delivery_time.get(resource) {
            if let Ok(elapsed) = last_time.elapsed() {
                if elapsed < Duration::from_secs(self.throttling.min_interval_seconds) {
                    return false;
                }
            }
        }

        // Check max alerts per hour
        let hour_key = format!("{}-{}", resource, Local::now().format("%Y-%m-%d-%H"));
        let count = self.alerts_per_hour.get(&hour_key).copied().unwrap_or(0);
        if count >= self.throttling.max_alerts_per_hour {
            return false;
        }

        true
    }

    /// Acknowledge an alert
    pub fn acknowledge_alert(&mut self, alert_id: &str) -> Result<(), String> {
        if let Some(alert) = self.alerts.get_mut(alert_id) {
            alert.acknowledge();
            Ok(())
        } else {
            Err(format!("Alert {} not found", alert_id))
        }
    }

    /// Resolve an alert
    pub fn resolve_alert(&mut self, alert_id: &str) -> Result<(), String> {
        if let Some(alert) = self.alerts.get_mut(alert_id) {
            alert.resolve();
            Ok(())
        } else {
            Err(format!("Alert {} not found", alert_id))
        }
    }

    /// Mute an alert
    pub fn mute_alert(&mut self, alert_id: &str) -> Result<(), String> {
        if let Some(alert) = self.alerts.get_mut(alert_id) {
            alert.mute();
            Ok(())
        } else {
            Err(format!("Alert {} not found", alert_id))
        }
    }

    /// Get all active alerts
    pub fn get_active_alerts(&self) -> Vec<&Alert> {
        self.alerts
            .values()
            .filter(|a| a.status == AlertStatus::Active)
            .collect()
    }

    /// Get alerts by severity
    pub fn get_alerts_by_severity(&self, severity: AlertSeverity) -> Vec<&Alert> {
        self.alerts
            .values()
            .filter(|a| a.severity == severity)
            .collect()
    }

    /// Get delivery history
    pub fn get_delivery_history(&self) -> &[AlertDeliveryRecord] {
        &self.delivery_history
    }

    /// Get alert by ID
    pub fn get_alert(&self, alert_id: &str) -> Option<&Alert> {
        self.alerts.get(alert_id)
    }

    /// Get total alert count
    pub fn get_alert_count(&self) -> usize {
        self.alerts.len()
    }

    /// Get critical alert count
    pub fn get_critical_alert_count(&self) -> usize {
        self.alerts
            .values()
            .filter(|a| a.severity == AlertSeverity::Critical && a.status == AlertStatus::Active)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_creation() {
        let alert = Alert::new(
            "Test Alert".to_string(),
            "Test description".to_string(),
            AlertSeverity::High,
            "resource-1".to_string(),
            "Fix it".to_string(),
        );

        assert_eq!(alert.title, "Test Alert");
        assert_eq!(alert.severity, AlertSeverity::High);
        assert_eq!(alert.status, AlertStatus::Active);
        assert_eq!(alert.trigger_count, 1);
    }

    #[test]
    fn test_alert_acknowledge() {
        let mut alert = Alert::new(
            "Test".to_string(),
            "Test".to_string(),
            AlertSeverity::High,
            "resource".to_string(),
            "Fix".to_string(),
        );

        alert.acknowledge();
        assert_eq!(alert.status, AlertStatus::Acknowledged);
        assert!(alert.acknowledged_at.is_some());
    }

    #[test]
    fn test_alert_resolve() {
        let mut alert = Alert::new(
            "Test".to_string(),
            "Test".to_string(),
            AlertSeverity::High,
            "resource".to_string(),
            "Fix".to_string(),
        );

        alert.resolve();
        assert_eq!(alert.status, AlertStatus::Resolved);
        assert!(alert.resolved_at.is_some());
    }

    #[test]
    fn test_channel_config_creation() {
        let config = ChannelConfig::new(AlertChannel::Email, AlertSeverity::High, true);
        assert_eq!(config.channel, AlertChannel::Email);
        assert_eq!(config.severity_threshold, AlertSeverity::High);
        assert!(config.enabled);
    }

    #[test]
    fn test_alert_manager_creation() {
        let channels = vec![ChannelConfig::new(
            AlertChannel::Email,
            AlertSeverity::High,
            true,
        )];
        let manager = AlertManager::new(
            channels,
            ThrottlingConfig::default(),
            MutingConfig::default(),
        );

        assert_eq!(manager.get_alert_count(), 0);
    }

    #[test]
    fn test_alert_severity_ordering() {
        assert!(AlertSeverity::Low < AlertSeverity::Medium);
        assert!(AlertSeverity::Medium < AlertSeverity::High);
        assert!(AlertSeverity::High < AlertSeverity::Critical);
    }

    #[test]
    fn test_alert_severity_display() {
        assert_eq!(AlertSeverity::Low.to_string(), "Low");
        assert_eq!(AlertSeverity::Critical.to_string(), "Critical");
    }

    #[test]
    fn test_alert_channel_display() {
        assert_eq!(AlertChannel::Email.to_string(), "Email");
        assert_eq!(AlertChannel::Slack.to_string(), "Slack");
    }
}

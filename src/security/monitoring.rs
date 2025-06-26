/// Security Monitoring and Alerting System for LightningMD
/// Provides real-time security monitoring, threat detection, and automated alerting.

use crate::error::*;
use crate::security::policy::{PolicyViolation, ViolationSeverity, ViolationCategory};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::thread;

/// Security monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// Enable real-time monitoring
    pub enabled: bool,
    /// Monitoring interval in seconds
    pub monitoring_interval: Duration,
    /// Maximum number of events to keep in memory
    pub max_events: usize,
    /// Alert thresholds
    pub alert_thresholds: AlertThresholds,
    /// Notification settings
    pub notifications: NotificationConfig,
    /// Metrics collection settings
    pub metrics: MetricsConfig,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            monitoring_interval: Duration::from_secs(60),
            max_events: 10000,
            alert_thresholds: AlertThresholds::default(),
            notifications: NotificationConfig::default(),
            metrics: MetricsConfig::default(),
        }
    }
}

/// Alert threshold configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertThresholds {
    /// Critical violations per hour
    pub critical_per_hour: u32,
    /// High violations per hour
    pub high_per_hour: u32,
    /// Medium violations per hour
    pub medium_per_hour: u32,
    /// Failed security checks per hour
    pub failed_checks_per_hour: u32,
    /// Suspicious activity events per hour
    pub suspicious_events_per_hour: u32,
    /// Memory usage threshold (MB)
    pub memory_usage_mb: u64,
    /// CPU usage threshold (percentage)
    pub cpu_usage_percent: f64,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self {
            critical_per_hour: 1,
            high_per_hour: 5,
            medium_per_hour: 20,
            failed_checks_per_hour: 10,
            suspicious_events_per_hour: 15,
            memory_usage_mb: 500,
            cpu_usage_percent: 80.0,
        }
    }
}

/// Notification configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    /// Enable email notifications
    pub email_enabled: bool,
    /// Email recipients
    pub email_recipients: Vec<String>,
    /// Enable webhook notifications
    pub webhook_enabled: bool,
    /// Webhook URLs
    pub webhook_urls: Vec<String>,
    /// Enable Slack notifications
    pub slack_enabled: bool,
    /// Slack webhook URL
    pub slack_webhook: Option<String>,
    /// Enable log file notifications
    pub log_enabled: bool,
    /// Log file path
    pub log_file: Option<String>,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            email_enabled: false,
            email_recipients: Vec::new(),
            webhook_enabled: false,
            webhook_urls: Vec::new(),
            slack_enabled: false,
            slack_webhook: None,
            log_enabled: true,
            log_file: Some(".security/monitoring.log".to_string()),
        }
    }
}

/// Metrics collection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    /// Enable metrics collection
    pub enabled: bool,
    /// Metrics retention period in days
    pub retention_days: u32,
    /// Metrics export format
    pub export_format: MetricsFormat,
    /// Export interval in seconds
    pub export_interval: Duration,
    /// Metrics file path
    pub metrics_file: String,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            retention_days: 30,
            export_format: MetricsFormat::Json,
            export_interval: Duration::from_secs(300), // 5 minutes
            metrics_file: ".security/metrics.json".to_string(),
        }
    }
}

/// Metrics export format
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MetricsFormat {
    Json,
    Csv,
    Prometheus,
}

/// Security event types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SecurityEventType {
    /// XSS attempt detected
    XssAttempt,
    /// Injection attack detected
    InjectionAttempt,
    /// Suspicious input pattern
    SuspiciousInput,
    /// Rate limiting triggered
    RateLimitExceeded,
    /// Authentication failure
    AuthenticationFailure,
    /// Authorization failure
    AuthorizationFailure,
    /// Security check failed
    SecurityCheckFailed,
    /// Malicious URL detected
    MaliciousUrl,
    /// Secret exposure detected
    SecretExposure,
    /// Unusual activity pattern
    UnusualActivity,
    /// System resource abuse
    ResourceAbuse,
    /// Configuration violation
    ConfigurationViolation,
}

/// Security event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    /// Event ID
    pub id: String,
    /// Event type
    pub event_type: SecurityEventType,
    /// Event severity
    pub severity: ViolationSeverity,
    /// Event timestamp
    pub timestamp: SystemTime,
    /// Event source (e.g., file, function, module)
    pub source: String,
    /// Event description
    pub description: String,
    /// Additional event metadata
    pub metadata: HashMap<String, String>,
    /// IP address if applicable
    pub ip_address: Option<String>,
    /// User agent if applicable
    pub user_agent: Option<String>,
    /// Related violations
    pub violations: Vec<PolicyViolation>,
}

impl SecurityEvent {
    /// Create a new security event
    pub fn new(
        event_type: SecurityEventType,
        severity: ViolationSeverity,
        source: String,
        description: String,
    ) -> Self {
        Self {
            id: generate_event_id(),
            event_type,
            severity,
            timestamp: SystemTime::now(),
            source,
            description,
            metadata: HashMap::new(),
            ip_address: None,
            user_agent: None,
            violations: Vec::new(),
        }
    }

    /// Add metadata to the event
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Add IP address to the event
    pub fn with_ip_address(mut self, ip: String) -> Self {
        self.ip_address = Some(ip);
        self
    }

    /// Add user agent to the event
    pub fn with_user_agent(mut self, user_agent: String) -> Self {
        self.user_agent = Some(user_agent);
        self
    }

    /// Add violations to the event
    pub fn with_violations(mut self, violations: Vec<PolicyViolation>) -> Self {
        self.violations = violations;
        self
    }
}

/// Security metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityMetrics {
    /// Timestamp of metrics collection
    pub timestamp: SystemTime,
    /// Total events processed
    pub total_events: u64,
    /// Events by type
    pub events_by_type: HashMap<SecurityEventType, u64>,
    /// Events by severity
    pub events_by_severity: HashMap<ViolationSeverity, u64>,
    /// Events in the last hour
    pub events_last_hour: u64,
    /// Events in the last day
    pub events_last_day: u64,
    /// Current threat level
    pub threat_level: ThreatLevel,
    /// System resource usage
    pub resource_usage: ResourceUsage,
    /// Performance metrics
    pub performance: PerformanceMetrics,
}

/// Threat level assessment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ThreatLevel {
    /// Low threat level
    Low,
    /// Medium threat level
    Medium,
    /// High threat level
    High,
    /// Critical threat level
    Critical,
}

impl std::fmt::Display for ThreatLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThreatLevel::Low => write!(f, "LOW"),
            ThreatLevel::Medium => write!(f, "MEDIUM"),
            ThreatLevel::High => write!(f, "HIGH"),
            ThreatLevel::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// Resource usage metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    /// Memory usage in bytes
    pub memory_bytes: u64,
    /// CPU usage percentage
    pub cpu_percent: f64,
    /// Disk usage in bytes
    pub disk_bytes: u64,
    /// Network bytes received
    pub network_rx_bytes: u64,
    /// Network bytes transmitted
    pub network_tx_bytes: u64,
}

impl Default for ResourceUsage {
    fn default() -> Self {
        Self {
            memory_bytes: 0,
            cpu_percent: 0.0,
            disk_bytes: 0,
            network_rx_bytes: 0,
            network_tx_bytes: 0,
        }
    }
}

/// Performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Average processing time in microseconds
    pub avg_processing_time_us: u64,
    /// Request throughput per second
    pub requests_per_second: f64,
    /// Error rate percentage
    pub error_rate_percent: f64,
    /// Cache hit rate percentage
    pub cache_hit_rate_percent: f64,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            avg_processing_time_us: 0,
            requests_per_second: 0.0,
            error_rate_percent: 0.0,
            cache_hit_rate_percent: 0.0,
        }
    }
}

/// Security monitoring system
pub struct SecurityMonitor {
    config: MonitoringConfig,
    events: Arc<Mutex<VecDeque<SecurityEvent>>>,
    metrics: Arc<Mutex<SecurityMetrics>>,
    running: Arc<Mutex<bool>>,
    alert_handlers: Vec<Box<dyn AlertHandler + Send + Sync>>,
}

impl SecurityMonitor {
    /// Create a new security monitor
    pub fn new(config: MonitoringConfig) -> Self {
        Self {
            config,
            events: Arc::new(Mutex::new(VecDeque::new())),
            metrics: Arc::new(Mutex::new(SecurityMetrics {
                timestamp: SystemTime::now(),
                total_events: 0,
                events_by_type: HashMap::new(),
                events_by_severity: HashMap::new(),
                events_last_hour: 0,
                events_last_day: 0,
                threat_level: ThreatLevel::Low,
                resource_usage: ResourceUsage::default(),
                performance: PerformanceMetrics::default(),
            })),
            running: Arc::new(Mutex::new(false)),
            alert_handlers: Vec::new(),
        }
    }

    /// Add an alert handler
    pub fn add_alert_handler(&mut self, handler: Box<dyn AlertHandler + Send + Sync>) {
        self.alert_handlers.push(handler);
    }

    /// Start the security monitor
    pub fn start(&self) -> LMDResult<()> {
        if !self.config.enabled {
            return Ok(());
        }

        {
            let mut running = self.running.lock().unwrap();
            if *running {
                return Err(LMDError::Security("Monitor already running".to_string()));
            }
            *running = true;
        }

        // Start monitoring thread
        let events = Arc::clone(&self.events);
        let metrics = Arc::clone(&self.metrics);
        let running = Arc::clone(&self.running);
        let config = self.config.clone();

        thread::spawn(move || {
            Self::monitoring_loop(events, metrics, running, config);
        });

        Ok(())
    }

    /// Stop the security monitor
    pub fn stop(&self) {
        let mut running = self.running.lock().unwrap();
        *running = false;
    }

    /// Record a security event
    pub fn record_event(&self, event: SecurityEvent) -> LMDResult<()> {
        let mut events = self.events.lock().unwrap();
        
        // Maintain event queue size
        if events.len() >= self.config.max_events {
            events.pop_front();
        }
        
        events.push_back(event.clone());
        drop(events);

        // Update metrics
        self.update_metrics(&event)?;

        // Check for alerts
        self.check_alert_conditions(&event)?;

        Ok(())
    }

    /// Get current security metrics
    pub fn get_metrics(&self) -> SecurityMetrics {
        self.metrics.lock().unwrap().clone()
    }

    /// Get recent security events
    pub fn get_recent_events(&self, limit: usize) -> Vec<SecurityEvent> {
        let events = self.events.lock().unwrap();
        events.iter().rev().take(limit).cloned().collect()
    }

    /// Monitoring loop (runs in background thread)
    fn monitoring_loop(
        events: Arc<Mutex<VecDeque<SecurityEvent>>>,
        metrics: Arc<Mutex<SecurityMetrics>>,
        running: Arc<Mutex<bool>>,
        config: MonitoringConfig,
    ) {
        while *running.lock().unwrap() {
            // Collect system metrics
            if let Ok(mut metrics_guard) = metrics.lock() {
                metrics_guard.timestamp = SystemTime::now();
                metrics_guard.resource_usage = Self::collect_resource_usage();
                
                // Calculate threat level
                metrics_guard.threat_level = Self::calculate_threat_level(&*metrics_guard, &config);
            }

            // Export metrics if configured
            if config.metrics.enabled {
                if let Ok(metrics_data) = metrics.lock() {
                    if let Err(e) = Self::export_metrics(&*metrics_data, &config.metrics) {
                        eprintln!("Failed to export metrics: {}", e);
                    }
                }
            }

            // Sleep until next monitoring interval
            thread::sleep(config.monitoring_interval);
        }
    }

    /// Update metrics with new event
    fn update_metrics(&self, event: &SecurityEvent) -> LMDResult<()> {
        let mut metrics = self.metrics.lock().unwrap();
        
        metrics.total_events += 1;
        
        // Update event counts by type
        *metrics.events_by_type.entry(event.event_type.clone()).or_insert(0) += 1;
        
        // Update event counts by severity
        *metrics.events_by_severity.entry(event.severity.clone()).or_insert(0) += 1;
        
        // Update recent event counts
        let one_hour_ago = SystemTime::now() - Duration::from_secs(3600);
        let one_day_ago = SystemTime::now() - Duration::from_secs(86400);
        
        let events = self.events.lock().unwrap();
        metrics.events_last_hour = events.iter()
            .filter(|e| e.timestamp > one_hour_ago)
            .count() as u64;
        metrics.events_last_day = events.iter()
            .filter(|e| e.timestamp > one_day_ago)
            .count() as u64;
        
        Ok(())
    }

    /// Check alert conditions and trigger notifications
    fn check_alert_conditions(&self, event: &SecurityEvent) -> LMDResult<()> {
        let metrics = self.metrics.lock().unwrap();
        let thresholds = &self.config.alert_thresholds;
        
        // Check event-based thresholds
        let should_alert = match event.severity {
            ViolationSeverity::Critical => true, // Always alert on critical
            ViolationSeverity::High => {
                metrics.events_by_severity.get(&ViolationSeverity::High).unwrap_or(&0) 
                    >= &(thresholds.high_per_hour as u64)
            }
            ViolationSeverity::Medium => {
                metrics.events_by_severity.get(&ViolationSeverity::Medium).unwrap_or(&0) 
                    >= &(thresholds.medium_per_hour as u64)
            }
            _ => false,
        };

        if should_alert {
            self.trigger_alert(event, &*metrics)?;
        }

        Ok(())
    }

    /// Trigger security alert
    fn trigger_alert(&self, event: &SecurityEvent, metrics: &SecurityMetrics) -> LMDResult<()> {
        let alert = SecurityAlert {
            id: generate_event_id(),
            timestamp: SystemTime::now(),
            alert_type: AlertType::SecurityViolation,
            severity: event.severity.clone(),
            title: format!("Security Alert: {}", event.description),
            description: format!(
                "Security event {} detected. Threat level: {}. Recent events: {}",
                event.event_type,
                metrics.threat_level,
                metrics.events_last_hour
            ),
            event: Some(event.clone()),
            metrics: Some(metrics.clone()),
        };

        // Send notifications through all configured handlers
        for handler in &self.alert_handlers {
            if let Err(e) = handler.handle_alert(&alert) {
                eprintln!("Failed to send alert through handler: {}", e);
            }
        }

        Ok(())
    }

    /// Collect system resource usage
    fn collect_resource_usage() -> ResourceUsage {
        // TODO: Implement actual system resource collection
        // This would typically use system APIs or libraries like sysinfo
        ResourceUsage::default()
    }

    /// Calculate current threat level
    fn calculate_threat_level(metrics: &SecurityMetrics, config: &MonitoringConfig) -> ThreatLevel {
        let critical_count = metrics.events_by_severity.get(&ViolationSeverity::Critical).unwrap_or(&0);
        let high_count = metrics.events_by_severity.get(&ViolationSeverity::High).unwrap_or(&0);
        let medium_count = metrics.events_by_severity.get(&ViolationSeverity::Medium).unwrap_or(&0);

        if *critical_count > 0 {
            ThreatLevel::Critical
        } else if *high_count >= config.alert_thresholds.high_per_hour as u64 {
            ThreatLevel::High
        } else if *medium_count >= config.alert_thresholds.medium_per_hour as u64 {
            ThreatLevel::Medium
        } else {
            ThreatLevel::Low
        }
    }

    /// Export metrics to configured format
    fn export_metrics(metrics: &SecurityMetrics, config: &MetricsConfig) -> LMDResult<()> {
        match config.export_format {
            MetricsFormat::Json => {
                let json = serde_json::to_string_pretty(metrics)
                    .map_err(|e| LMDError::Security(format!("Failed to serialize metrics: {}", e)))?;
                std::fs::write(&config.metrics_file, json)
                    .map_err(|e| LMDError::Security(format!("Failed to write metrics file: {}", e)))?;
            }
            MetricsFormat::Csv => {
                // TODO: Implement CSV export
            }
            MetricsFormat::Prometheus => {
                // TODO: Implement Prometheus export
            }
        }
        Ok(())
    }
}

/// Security alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAlert {
    /// Alert ID
    pub id: String,
    /// Alert timestamp
    pub timestamp: SystemTime,
    /// Alert type
    pub alert_type: AlertType,
    /// Alert severity
    pub severity: ViolationSeverity,
    /// Alert title
    pub title: String,
    /// Alert description
    pub description: String,
    /// Associated security event
    pub event: Option<SecurityEvent>,
    /// Current security metrics
    pub metrics: Option<SecurityMetrics>,
}

/// Alert types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AlertType {
    SecurityViolation,
    SystemResource,
    PerformanceDegradation,
    ConfigurationChange,
    SuspiciousActivity,
}

/// Trait for alert handlers
pub trait AlertHandler {
    fn handle_alert(&self, alert: &SecurityAlert) -> LMDResult<()>;
}

/// Console alert handler
pub struct ConsoleAlertHandler;

impl AlertHandler for ConsoleAlertHandler {
    fn handle_alert(&self, alert: &SecurityAlert) -> LMDResult<()> {
        println!("🚨 SECURITY ALERT: {}", alert.title);
        println!("   Severity: {}", alert.severity);
        println!("   Description: {}", alert.description);
        if let Some(ref event) = alert.event {
            println!("   Source: {}", event.source);
            println!("   Event Type: {:?}", event.event_type);
        }
        println!("   Time: {:?}", alert.timestamp);
        println!();
        Ok(())
    }
}

/// Log file alert handler
pub struct LogAlertHandler {
    log_file: String,
}

impl LogAlertHandler {
    pub fn new(log_file: String) -> Self {
        Self { log_file }
    }
}

impl AlertHandler for LogAlertHandler {
    fn handle_alert(&self, alert: &SecurityAlert) -> LMDResult<()> {
        let log_entry = format!(
            "{:?} [{}] {}: {}\n",
            alert.timestamp,
            alert.severity,
            alert.title,
            alert.description
        );
        
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)
            .and_then(|mut file| {
                use std::io::Write;
                file.write_all(log_entry.as_bytes())
            })
            .map_err(|e| LMDError::Security(format!("Failed to write to log file: {}", e)))?;
        
        Ok(())
    }
}

/// Webhook alert handler
pub struct WebhookAlertHandler {
    webhook_url: String,
}

impl WebhookAlertHandler {
    pub fn new(webhook_url: String) -> Self {
        Self { webhook_url }
    }
}

impl AlertHandler for WebhookAlertHandler {
    fn handle_alert(&self, alert: &SecurityAlert) -> LMDResult<()> {
        let payload = serde_json::json!({
            "alert_id": alert.id,
            "timestamp": alert.timestamp.duration_since(UNIX_EPOCH).unwrap().as_secs(),
            "severity": alert.severity,
            "title": alert.title,
            "description": alert.description,
            "alert_type": alert.alert_type
        });

        // TODO: Implement actual HTTP request
        // This would typically use a library like reqwest
        println!("Would send webhook to {}: {}", self.webhook_url, payload);
        Ok(())
    }
}

/// Generate a unique event ID
fn generate_event_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("evt_{}", timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_event_creation() {
        let event = SecurityEvent::new(
            SecurityEventType::XssAttempt,
            ViolationSeverity::Critical,
            "test_function".to_string(),
            "XSS attempt detected".to_string(),
        );

        assert_eq!(event.event_type, SecurityEventType::XssAttempt);
        assert_eq!(event.severity, ViolationSeverity::Critical);
        assert_eq!(event.source, "test_function");
        assert!(!event.id.is_empty());
    }

    #[test]
    fn test_monitoring_config_default() {
        let config = MonitoringConfig::default();
        assert!(config.enabled);
        assert_eq!(config.alert_thresholds.critical_per_hour, 1);
        assert!(config.notifications.log_enabled);
    }

    #[test]
    fn test_security_monitor_creation() {
        let config = MonitoringConfig::default();
        let monitor = SecurityMonitor::new(config);
        
        let metrics = monitor.get_metrics();
        assert_eq!(metrics.total_events, 0);
        assert_eq!(metrics.threat_level, ThreatLevel::Low);
    }

    #[test]
    fn test_threat_level_calculation() {
        let mut metrics = SecurityMetrics {
            timestamp: SystemTime::now(),
            total_events: 0,
            events_by_type: HashMap::new(),
            events_by_severity: HashMap::new(),
            events_last_hour: 0,
            events_last_day: 0,
            threat_level: ThreatLevel::Low,
            resource_usage: ResourceUsage::default(),
            performance: PerformanceMetrics::default(),
        };

        let config = MonitoringConfig::default();

        // Low threat level
        let threat_level = SecurityMonitor::calculate_threat_level(&metrics, &config);
        assert_eq!(threat_level, ThreatLevel::Low);

        // Critical threat level
        metrics.events_by_severity.insert(ViolationSeverity::Critical, 1);
        let threat_level = SecurityMonitor::calculate_threat_level(&metrics, &config);
        assert_eq!(threat_level, ThreatLevel::Critical);
    }

    #[test]
    fn test_console_alert_handler() {
        let handler = ConsoleAlertHandler;
        let alert = SecurityAlert {
            id: "test_alert".to_string(),
            timestamp: SystemTime::now(),
            alert_type: AlertType::SecurityViolation,
            severity: ViolationSeverity::Critical,
            title: "Test Alert".to_string(),
            description: "Test alert description".to_string(),
            event: None,
            metrics: None,
        };

        // Should not panic
        handler.handle_alert(&alert).unwrap();
    }
}
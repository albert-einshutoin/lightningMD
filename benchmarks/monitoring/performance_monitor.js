/**
 * Automated Performance Monitoring System
 * Continuous performance tracking and regression detection
 */

const fs = require('fs-extra');
const path = require('path');
const cron = require('node-cron');
const nodemailer = require('nodemailer');
const { execSync } = require('child_process');

class PerformanceMonitor {
    constructor(config = {}) {
        this.config = {
            // Monitoring schedule (daily at 2 AM)
            schedule: '0 2 * * *',
            
            // Performance thresholds
            thresholds: {
                processingTime: {
                    warning: 50,  // ms
                    critical: 100 // ms
                },
                memoryUsage: {
                    warning: 512,  // MB
                    critical: 1024 // MB
                },
                throughput: {
                    warning: 50,   // MB/s
                    critical: 25   // MB/s
                },
                errorRate: {
                    warning: 0.1,  // %
                    critical: 1.0  // %
                }
            },
            
            // Regression detection
            regression: {
                lookbackDays: 7,
                significantChange: 0.2, // 20% change
                minSamples: 3
            },
            
            // Alerting
            alerts: {
                email: {
                    enabled: false,
                    smtp: {
                        host: 'smtp.gmail.com',
                        port: 587,
                        secure: false
                    },
                    from: 'lightningmd-monitor@example.com',
                    to: ['dev-team@example.com']
                },
                webhook: {
                    enabled: false,
                    url: 'https://hooks.slack.com/services/YOUR/SLACK/WEBHOOK'
                }
            },
            
            // Storage
            dataDir: path.join(__dirname, '../monitoring/data'),
            retentionDays: 90,
            
            ...config
        };

        this.isRunning = false;
        this.cronJob = null;
        this.historyFile = path.join(this.config.dataDir, 'performance_history.json');
        this.alertsFile = path.join(this.config.dataDir, 'alerts_history.json');
        
        // Ensure data directory exists
        fs.ensureDirSync(this.config.dataDir);
        
        // Initialize history files if they don't exist
        this.initializeFiles();
    }

    initializeFiles() {
        if (!fs.existsSync(this.historyFile)) {
            fs.writeJsonSync(this.historyFile, {
                version: '1.0',
                created: new Date().toISOString(),
                measurements: []
            });
        }
        
        if (!fs.existsSync(this.alertsFile)) {
            fs.writeJsonSync(this.alertsFile, {
                version: '1.0',
                created: new Date().toISOString(),
                alerts: []
            });
        }
    }

    start() {
        if (this.isRunning) {
            console.log('Performance monitor is already running');
            return;
        }

        console.log(`Starting performance monitor with schedule: ${this.config.schedule}`);
        
        // Schedule regular performance checks
        this.cronJob = cron.schedule(this.config.schedule, async () => {
            await this.runPerformanceCheck();
        }, {
            scheduled: false
        });
        
        this.cronJob.start();
        this.isRunning = true;
        
        console.log('Performance monitor started successfully');
    }

    stop() {
        if (!this.isRunning) {
            console.log('Performance monitor is not running');
            return;
        }

        if (this.cronJob) {
            this.cronJob.stop();
            this.cronJob = null;
        }
        
        this.isRunning = false;
        console.log('Performance monitor stopped');
    }

    async runPerformanceCheck() {
        console.log('Starting scheduled performance check...');
        
        try {
            // Run benchmark suite
            const benchmarkResults = await this.runBenchmarks();
            
            // Analyze results
            const analysis = await this.analyzeResults(benchmarkResults);
            
            // Store results
            await this.storeResults(analysis);
            
            // Check for regressions
            const regressions = await this.detectRegressions();
            
            // Check thresholds and send alerts
            await this.checkThresholds(analysis);
            
            // Clean up old data
            await this.cleanupOldData();
            
            console.log('Performance check completed successfully');
            
        } catch (error) {
            console.error('Performance check failed:', error);
            await this.sendAlert({
                type: 'error',
                severity: 'critical',
                title: 'Performance Check Failed',
                message: `Automated performance check failed: ${error.message}`,
                timestamp: new Date().toISOString()
            });
        }
    }

    async runBenchmarks() {
        console.log('Running benchmark suite...');
        
        const BenchmarkRunner = require('../framework/runner');
        
        const runner = new BenchmarkRunner({
            iterations: 500, // Reduced for monitoring
            outputDir: path.join(this.config.dataDir, 'temp'),
            includeCompetitors: true,
            includeLightningMD: true,
            generateReports: false // Skip report generation for monitoring
        });
        
        // Capture results without full report generation
        const originalResults = await runner.run();
        
        return originalResults;
    }

    async analyzeResults(benchmarkResults) {
        const PerformanceAnalyzer = require('../framework/performance_analyzer');
        const analyzer = new PerformanceAnalyzer();
        
        const analysis = await analyzer.analyze(benchmarkResults);
        
        // Extract key metrics for monitoring
        const metrics = this.extractKeyMetrics(benchmarkResults, analysis);
        
        return {
            timestamp: new Date().toISOString(),
            metrics,
            fullAnalysis: analysis,
            systemInfo: benchmarkResults.metadata
        };
    }

    extractKeyMetrics(benchmarkResults, analysis) {
        const metrics = {
            lightningMD: {
                avgProcessingTime: 0,
                memoryUsage: 0,
                throughput: 0,
                errorRate: 0
            },
            competitors: {},
            improvements: analysis.summary?.improvements || {}
        };

        // Extract LightningMD metrics
        const lmdResults = benchmarkResults.competitors?.rust?.lightningmd || {};
        const validLmdResults = Object.values(lmdResults).filter(r => !r.failed && r.times);
        
        if (validLmdResults.length > 0) {
            metrics.lightningMD.avgProcessingTime = 
                validLmdResults.reduce((sum, r) => sum + r.times.mean, 0) / validLmdResults.length;
            
            metrics.lightningMD.memoryUsage = 
                validLmdResults.reduce((sum, r) => sum + (r.memory?.heapUsed || r.memory?.rss || 0), 0) / validLmdResults.length / 1024 / 1024;
            
            metrics.lightningMD.throughput = 
                validLmdResults.reduce((sum, r) => sum + (r.throughput?.mbPerSecond || 0), 0) / validLmdResults.length;
            
            // Calculate error rate
            const totalResults = Object.keys(lmdResults).length;
            const failedResults = Object.values(lmdResults).filter(r => r.failed).length;
            metrics.lightningMD.errorRate = totalResults > 0 ? (failedResults / totalResults) * 100 : 0;
        }

        // Extract competitor metrics for comparison
        if (benchmarkResults.competitors?.javascript) {
            for (const [parser, results] of Object.entries(benchmarkResults.competitors.javascript)) {
                const validResults = Object.values(results).filter(r => !r.failed && r.times);
                if (validResults.length > 0) {
                    metrics.competitors[`js:${parser}`] = {
                        avgProcessingTime: validResults.reduce((sum, r) => sum + r.times.mean, 0) / validResults.length,
                        memoryUsage: validResults.reduce((sum, r) => sum + (r.memory?.heapUsed || 0), 0) / validResults.length / 1024 / 1024,
                        throughput: validResults.reduce((sum, r) => sum + (r.throughput?.mbPerSecond || 0), 0) / validResults.length
                    };
                }
            }
        }

        if (benchmarkResults.competitors?.rust) {
            for (const [parser, results] of Object.entries(benchmarkResults.competitors.rust)) {
                if (parser === 'lightningmd') continue;
                
                const validResults = Object.values(results).filter(r => !r.failed && r.times);
                if (validResults.length > 0) {
                    metrics.competitors[`rust:${parser}`] = {
                        avgProcessingTime: validResults.reduce((sum, r) => sum + r.times.mean, 0) / validResults.length,
                        memoryUsage: validResults.reduce((sum, r) => sum + (r.memory?.heapUsed || r.memory?.rss || 0), 0) / validResults.length / 1024 / 1024,
                        throughput: validResults.reduce((sum, r) => sum + (r.throughput?.mbPerSecond || 0), 0) / validResults.length
                    };
                }
            }
        }

        return metrics;
    }

    async storeResults(analysis) {
        const history = fs.readJsonSync(this.historyFile);
        
        // Add new measurement
        history.measurements.push(analysis);
        
        // Keep only recent measurements (within retention period)
        const cutoffDate = new Date();
        cutoffDate.setDate(cutoffDate.getDate() - this.config.retentionDays);
        
        history.measurements = history.measurements.filter(m => 
            new Date(m.timestamp) > cutoffDate
        );
        
        // Update metadata
        history.lastUpdated = new Date().toISOString();
        history.totalMeasurements = history.measurements.length;
        
        fs.writeJsonSync(this.historyFile, history, { spaces: 2 });
        
        console.log(`Stored performance measurement. Total history: ${history.measurements.length} records`);
    }

    async detectRegressions() {
        const history = fs.readJsonSync(this.historyFile);
        const measurements = history.measurements;
        
        if (measurements.length < this.config.regression.minSamples) {
            console.log('Insufficient data for regression detection');
            return [];
        }

        const regressions = [];
        const cutoffDate = new Date();
        cutoffDate.setDate(cutoffDate.getDate() - this.config.regression.lookbackDays);
        
        // Get recent measurements
        const recentMeasurements = measurements.filter(m => 
            new Date(m.timestamp) > cutoffDate
        );
        
        if (recentMeasurements.length < 2) {
            console.log('Insufficient recent data for regression detection');
            return [];
        }

        // Analyze trends in key metrics
        const latest = recentMeasurements[recentMeasurements.length - 1];
        const baseline = recentMeasurements[0];
        
        // Check processing time regression
        const timeChange = (latest.metrics.lightningMD.avgProcessingTime - baseline.metrics.lightningMD.avgProcessingTime) / baseline.metrics.lightningMD.avgProcessingTime;
        
        if (Math.abs(timeChange) > this.config.regression.significantChange) {
            regressions.push({
                metric: 'processing_time',
                change: timeChange,
                severity: timeChange > 0 ? 'degradation' : 'improvement',
                current: latest.metrics.lightningMD.avgProcessingTime,
                baseline: baseline.metrics.lightningMD.avgProcessingTime,
                percentage: (timeChange * 100).toFixed(1)
            });
        }

        // Check memory usage regression
        const memoryChange = (latest.metrics.lightningMD.memoryUsage - baseline.metrics.lightningMD.memoryUsage) / baseline.metrics.lightningMD.memoryUsage;
        
        if (Math.abs(memoryChange) > this.config.regression.significantChange) {
            regressions.push({
                metric: 'memory_usage',
                change: memoryChange,
                severity: memoryChange > 0 ? 'degradation' : 'improvement',
                current: latest.metrics.lightningMD.memoryUsage,
                baseline: baseline.metrics.lightningMD.memoryUsage,
                percentage: (memoryChange * 100).toFixed(1)
            });
        }

        // Check throughput regression
        const throughputChange = (latest.metrics.lightningMD.throughput - baseline.metrics.lightningMD.throughput) / baseline.metrics.lightningMD.throughput;
        
        if (Math.abs(throughputChange) > this.config.regression.significantChange) {
            regressions.push({
                metric: 'throughput',
                change: throughputChange,
                severity: throughputChange < 0 ? 'degradation' : 'improvement',
                current: latest.metrics.lightningMD.throughput,
                baseline: baseline.metrics.lightningMD.throughput,
                percentage: (throughputChange * 100).toFixed(1)
            });
        }

        if (regressions.length > 0) {
            console.log(`Detected ${regressions.length} performance regressions`);
            
            // Send regression alerts
            for (const regression of regressions) {
                if (regression.severity === 'degradation') {
                    await this.sendAlert({
                        type: 'regression',
                        severity: 'warning',
                        title: `Performance Regression Detected: ${regression.metric}`,
                        message: `${regression.metric} has degraded by ${regression.percentage}% over the last ${this.config.regression.lookbackDays} days`,
                        details: regression,
                        timestamp: new Date().toISOString()
                    });
                }
            }
        }

        return regressions;
    }

    async checkThresholds(analysis) {
        const alerts = [];
        const metrics = analysis.metrics.lightningMD;
        
        // Check processing time thresholds
        if (metrics.avgProcessingTime > this.config.thresholds.processingTime.critical) {
            alerts.push({
                type: 'threshold',
                severity: 'critical',
                metric: 'processing_time',
                value: metrics.avgProcessingTime,
                threshold: this.config.thresholds.processingTime.critical,
                title: 'Critical: High Processing Time',
                message: `Average processing time (${metrics.avgProcessingTime.toFixed(2)}ms) exceeds critical threshold (${this.config.thresholds.processingTime.critical}ms)`
            });
        } else if (metrics.avgProcessingTime > this.config.thresholds.processingTime.warning) {
            alerts.push({
                type: 'threshold',
                severity: 'warning',
                metric: 'processing_time',
                value: metrics.avgProcessingTime,
                threshold: this.config.thresholds.processingTime.warning,
                title: 'Warning: Elevated Processing Time',
                message: `Average processing time (${metrics.avgProcessingTime.toFixed(2)}ms) exceeds warning threshold (${this.config.thresholds.processingTime.warning}ms)`
            });
        }

        // Check memory usage thresholds
        if (metrics.memoryUsage > this.config.thresholds.memoryUsage.critical) {
            alerts.push({
                type: 'threshold',
                severity: 'critical',
                metric: 'memory_usage',
                value: metrics.memoryUsage,
                threshold: this.config.thresholds.memoryUsage.critical,
                title: 'Critical: High Memory Usage',
                message: `Average memory usage (${metrics.memoryUsage.toFixed(1)}MB) exceeds critical threshold (${this.config.thresholds.memoryUsage.critical}MB)`
            });
        } else if (metrics.memoryUsage > this.config.thresholds.memoryUsage.warning) {
            alerts.push({
                type: 'threshold',
                severity: 'warning',
                metric: 'memory_usage',
                value: metrics.memoryUsage,
                threshold: this.config.thresholds.memoryUsage.warning,
                title: 'Warning: Elevated Memory Usage',
                message: `Average memory usage (${metrics.memoryUsage.toFixed(1)}MB) exceeds warning threshold (${this.config.thresholds.memoryUsage.warning}MB)`
            });
        }

        // Check throughput thresholds
        if (metrics.throughput < this.config.thresholds.throughput.critical) {
            alerts.push({
                type: 'threshold',
                severity: 'critical',
                metric: 'throughput',
                value: metrics.throughput,
                threshold: this.config.thresholds.throughput.critical,
                title: 'Critical: Low Throughput',
                message: `Average throughput (${metrics.throughput.toFixed(1)} MB/s) below critical threshold (${this.config.thresholds.throughput.critical} MB/s)`
            });
        } else if (metrics.throughput < this.config.thresholds.throughput.warning) {
            alerts.push({
                type: 'threshold',
                severity: 'warning',
                metric: 'throughput',
                value: metrics.throughput,
                threshold: this.config.thresholds.throughput.warning,
                title: 'Warning: Reduced Throughput',
                message: `Average throughput (${metrics.throughput.toFixed(1)} MB/s) below warning threshold (${this.config.thresholds.throughput.warning} MB/s)`
            });
        }

        // Check error rate thresholds
        if (metrics.errorRate > this.config.thresholds.errorRate.critical) {
            alerts.push({
                type: 'threshold',
                severity: 'critical',
                metric: 'error_rate',
                value: metrics.errorRate,
                threshold: this.config.thresholds.errorRate.critical,
                title: 'Critical: High Error Rate',
                message: `Error rate (${metrics.errorRate.toFixed(1)}%) exceeds critical threshold (${this.config.thresholds.errorRate.critical}%)`
            });
        } else if (metrics.errorRate > this.config.thresholds.errorRate.warning) {
            alerts.push({
                type: 'threshold',
                severity: 'warning',
                metric: 'error_rate',
                value: metrics.errorRate,
                threshold: this.config.thresholds.errorRate.warning,
                title: 'Warning: Elevated Error Rate',
                message: `Error rate (${metrics.errorRate.toFixed(1)}%) exceeds warning threshold (${this.config.thresholds.errorRate.warning}%)`
            });
        }

        // Send alerts
        for (const alert of alerts) {
            await this.sendAlert({
                ...alert,
                timestamp: new Date().toISOString()
            });
        }

        return alerts;
    }

    async sendAlert(alert) {
        console.log(`Alert: ${alert.severity.toUpperCase()} - ${alert.title}`);
        console.log(`Message: ${alert.message}`);
        
        // Store alert in history
        const alertsHistory = fs.readJsonSync(this.alertsFile);
        alertsHistory.alerts.push(alert);
        
        // Keep only recent alerts
        const cutoffDate = new Date();
        cutoffDate.setDate(cutoffDate.getDate() - this.config.retentionDays);
        
        alertsHistory.alerts = alertsHistory.alerts.filter(a => 
            new Date(a.timestamp) > cutoffDate
        );
        
        fs.writeJsonSync(this.alertsFile, alertsHistory, { spaces: 2 });
        
        // Send email alerts
        if (this.config.alerts.email.enabled) {
            await this.sendEmailAlert(alert);
        }
        
        // Send webhook alerts
        if (this.config.alerts.webhook.enabled) {
            await this.sendWebhookAlert(alert);
        }
    }

    async sendEmailAlert(alert) {
        try {
            const transporter = nodemailer.createTransporter(this.config.alerts.email.smtp);
            
            const mailOptions = {
                from: this.config.alerts.email.from,
                to: this.config.alerts.email.to.join(','),
                subject: `[LightningMD] ${alert.severity.toUpperCase()}: ${alert.title}`,
                html: this.generateEmailHTML(alert)
            };
            
            await transporter.sendMail(mailOptions);
            console.log('Email alert sent successfully');
            
        } catch (error) {
            console.error('Failed to send email alert:', error);
        }
    }

    async sendWebhookAlert(alert) {
        try {
            const fetch = require('node-fetch');
            
            const payload = {
                text: `🚨 LightningMD Alert: ${alert.title}`,
                attachments: [{
                    color: alert.severity === 'critical' ? 'danger' : 'warning',
                    fields: [
                        {
                            title: 'Severity',
                            value: alert.severity.toUpperCase(),
                            short: true
                        },
                        {
                            title: 'Type',
                            value: alert.type,
                            short: true
                        },
                        {
                            title: 'Message',
                            value: alert.message,
                            short: false
                        },
                        {
                            title: 'Timestamp',
                            value: alert.timestamp,
                            short: true
                        }
                    ]
                }]
            };
            
            const response = await fetch(this.config.alerts.webhook.url, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(payload)
            });
            
            if (response.ok) {
                console.log('Webhook alert sent successfully');
            } else {
                console.error('Failed to send webhook alert:', response.statusText);
            }
            
        } catch (error) {
            console.error('Failed to send webhook alert:', error);
        }
    }

    generateEmailHTML(alert) {
        return `
<!DOCTYPE html>
<html>
<head>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .alert { padding: 15px; border-radius: 5px; margin: 10px 0; }
        .critical { background-color: #ffebee; border-left: 5px solid #f44336; }
        .warning { background-color: #fff3e0; border-left: 5px solid #ff9800; }
        .info { background-color: #e3f2fd; border-left: 5px solid #2196f3; }
        .details { background-color: #f5f5f5; padding: 10px; margin: 10px 0; border-radius: 3px; }
        .timestamp { color: #666; font-size: 0.9em; }
    </style>
</head>
<body>
    <h2>LightningMD Performance Alert</h2>
    
    <div class="alert ${alert.severity}">
        <h3>${alert.title}</h3>
        <p><strong>Severity:</strong> ${alert.severity.toUpperCase()}</p>
        <p><strong>Type:</strong> ${alert.type}</p>
        <p><strong>Message:</strong> ${alert.message}</p>
        
        ${alert.details ? `
        <div class="details">
            <h4>Details:</h4>
            <pre>${JSON.stringify(alert.details, null, 2)}</pre>
        </div>
        ` : ''}
        
        <p class="timestamp"><strong>Timestamp:</strong> ${alert.timestamp}</p>
    </div>
    
    <hr>
    <p><em>This alert was generated by the LightningMD Performance Monitoring System.</em></p>
    <p><em>To configure alerts or view performance history, visit the monitoring dashboard.</em></p>
</body>
</html>
        `;
    }

    async cleanupOldData() {
        try {
            // Clean up temporary benchmark files
            const tempDir = path.join(this.config.dataDir, 'temp');
            if (fs.existsSync(tempDir)) {
                fs.removeSync(tempDir);
            }
            
            // Clean up old monitoring data (already handled in storeResults)
            console.log('Cleanup completed');
            
        } catch (error) {
            console.error('Cleanup failed:', error);
        }
    }

    // Manual performance check (can be triggered outside of schedule)
    async runManualCheck() {
        console.log('Running manual performance check...');
        await this.runPerformanceCheck();
    }

    // Get performance history
    getPerformanceHistory(days = 30) {
        const history = fs.readJsonSync(this.historyFile);
        const cutoffDate = new Date();
        cutoffDate.setDate(cutoffDate.getDate() - days);
        
        return history.measurements.filter(m => 
            new Date(m.timestamp) > cutoffDate
        );
    }

    // Get alerts history
    getAlertsHistory(days = 30) {
        const alertsHistory = fs.readJsonSync(this.alertsFile);
        const cutoffDate = new Date();
        cutoffDate.setDate(cutoffDate.getDate() - days);
        
        return alertsHistory.alerts.filter(a => 
            new Date(a.timestamp) > cutoffDate
        );
    }

    // Generate monitoring dashboard data
    generateDashboardData() {
        const history = this.getPerformanceHistory(30);
        const alerts = this.getAlertsHistory(7);
        
        const latest = history.length > 0 ? history[history.length - 1] : null;
        
        return {
            current: latest,
            trends: this.calculateTrends(history),
            alerts: alerts,
            status: this.calculateOverallStatus(latest, alerts)
        };
    }

    calculateTrends(history) {
        if (history.length < 2) return null;
        
        const recent = history.slice(-7); // Last 7 measurements
        const older = history.slice(-14, -7); // Previous 7 measurements
        
        if (recent.length === 0 || older.length === 0) return null;
        
        const recentAvg = {
            processingTime: recent.reduce((sum, h) => sum + h.metrics.lightningMD.avgProcessingTime, 0) / recent.length,
            memoryUsage: recent.reduce((sum, h) => sum + h.metrics.lightningMD.memoryUsage, 0) / recent.length,
            throughput: recent.reduce((sum, h) => sum + h.metrics.lightningMD.throughput, 0) / recent.length
        };
        
        const olderAvg = {
            processingTime: older.reduce((sum, h) => sum + h.metrics.lightningMD.avgProcessingTime, 0) / older.length,
            memoryUsage: older.reduce((sum, h) => sum + h.metrics.lightningMD.memoryUsage, 0) / older.length,
            throughput: older.reduce((sum, h) => sum + h.metrics.lightningMD.throughput, 0) / older.length
        };
        
        return {
            processingTime: ((recentAvg.processingTime - olderAvg.processingTime) / olderAvg.processingTime * 100).toFixed(1),
            memoryUsage: ((recentAvg.memoryUsage - olderAvg.memoryUsage) / olderAvg.memoryUsage * 100).toFixed(1),
            throughput: ((recentAvg.throughput - olderAvg.throughput) / olderAvg.throughput * 100).toFixed(1)
        };
    }

    calculateOverallStatus(latest, recentAlerts) {
        if (!latest) return 'unknown';
        
        // Check for critical alerts in last 24 hours
        const last24h = new Date();
        last24h.setHours(last24h.getHours() - 24);
        
        const criticalAlerts = recentAlerts.filter(a => 
            a.severity === 'critical' && new Date(a.timestamp) > last24h
        );
        
        if (criticalAlerts.length > 0) return 'critical';
        
        const warningAlerts = recentAlerts.filter(a => 
            a.severity === 'warning' && new Date(a.timestamp) > last24h
        );
        
        if (warningAlerts.length > 0) return 'warning';
        
        // Check current metrics against thresholds
        const metrics = latest.metrics.lightningMD;
        
        if (metrics.avgProcessingTime > this.config.thresholds.processingTime.warning ||
            metrics.memoryUsage > this.config.thresholds.memoryUsage.warning ||
            metrics.throughput < this.config.thresholds.throughput.warning ||
            metrics.errorRate > this.config.thresholds.errorRate.warning) {
            return 'warning';
        }
        
        return 'healthy';
    }
}

module.exports = PerformanceMonitor;
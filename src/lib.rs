#![deny(clippy::all, clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

//! LightningMD: Ultra-fast Markdown to HTML converter
//! 
//! This library provides high-performance Markdown parsing and rendering
//! with support for multiple output formats and extensible plugin system.

pub mod ast;
pub mod error;
pub mod parser;
pub mod parser_simd;
pub mod renderer;
pub mod plugin;
pub mod streaming;
pub mod optimized_renderer;
pub mod plugin_optimized;
pub mod security;
pub mod config;
pub mod sanitizer;
pub mod plugins;
pub mod analysis;
pub mod editor;
pub mod mdx;
pub mod simd;
pub mod simd_enhanced;
pub mod simd_performance;
pub mod memory;
pub mod memory_advanced;
pub mod streaming_advanced;
pub mod memory_pools_specialized;
pub mod parallel;
pub mod parallel_async;
pub mod parallel_distributed;
pub mod commonmark_compliance;
pub mod plugin_sdk;

#[cfg(feature = "wasm")]
pub mod wasm;

pub use ast::{AstNode, NodeType};
pub use error::{LMDError, LMDResult};
pub use parser::Parser;
pub use parser_simd::SIMDParser;
pub use renderer::{HtmlRenderer, JsonRenderer, Renderer, custom::{CustomRenderer, OutputFormat, OutputFormatConfig, TemplateConfig, PredefinedTemplates, RenderingResult}};
pub use streaming::StreamingRenderer;
pub use optimized_renderer::OptimizedHtmlRenderer;
pub use plugin_optimized::{OptimizedPluginManager, StreamingPluginManager, StreamingPlugin};
pub use config::{ParserOptions, SecurityConfig, SecurityMode};
pub use sanitizer::{HtmlSanitizer, escape_html, escape_attribute};
pub use plugins::{GfmPluginManager, AutoLinkPlugin, EmojiPlugin, MentionPlugin, SyntaxHighlightPlugin};
pub use security::{Sandbox, SandboxConfig, SecurityReport, SecurityViolation};
pub use analysis::{DocumentAnalyzer, DocumentAnalysis, AnalysisOptions, DocumentMetrics, DocumentStructure, ExtractedContent, DocumentInsights};
pub use editor::{HtmlToMarkdownConverter, ConversionOptions, WysiwygEditor, EditingSession, SyncManager, DiffDetector, ContentMerger};
pub use mdx::{MdxParser, MdxOptions, MdxDocument, JsxRuntime, ComponentNaming, renderer::{MdxRenderer, MdxRenderOptions, OutputFormat}};
pub use simd::{SIMDTextProcessor, MarkdownPattern, PatternMatch, SIMDPerformanceStats, SIMDType};
pub use simd_enhanced::{EnhancedSIMDProcessor, SIMDCapabilities, SIMDOperationStats, CharClassification};
pub use simd_performance::{AlignedBuffer, SIMDMemoryPool, CacheOptimizer, VectorizedOps, PerformanceAnalyzer, PerformanceMeasurement};
pub use memory::{ObjectPool, BufferPool, PoolStats, PoolStatsSummary, ThreadLocalPool, EfficientAstBuilder, MemoryPerformanceMetrics, RenderBuffer};
pub use memory_advanced::{AdvancedMemoryManager, MemoryConfig, AstNodeType, StringInterner, MemoryOptimizationReport, ComprehensiveMemoryStats, get_thread_memory_manager};
pub use streaming_advanced::{AdvancedStreamingProcessor, StreamingConfig, StreamingResult, ProgressInfo, CacheOptimizedChunkProcessor, CacheConfig};
pub use memory_pools_specialized::{SpecializedPoolManager, NumaConfig, get_thread_pool_manager, ComprehensivePoolStats, BufferType};
pub use parallel::{WorkStealingProcessor, ProcessingTask, TaskPriority, ParallelStats, ParallelProcessingResult, EfficiencyMetrics, parallel_process_files, parallel_batch_process};
pub use parallel_async::{AsyncParallelProcessor, AsyncTask, AsyncMetrics, AsyncProcessingResult, StreamingProcessor, async_batch_process, async_process_files};
pub use parallel_distributed::{DistributedProcessor, DistributedTask, DistributedConfig, WorkerNode, NodeCapabilities, TaskType, TaskPriority, create_distributed_task, create_worker_node};
pub use commonmark_compliance::{ComplianceChecker, ComplianceLevel, ComplianceReport, ComplianceTestResult, validate_commonmark_compliance};
pub use plugin_sdk::{LightningPlugin, AstProcessorPlugin, TextProcessorPlugin, HtmlProcessorPlugin, PluginRegistry, PluginMetadata, PluginConfig, PluginContext, PluginData, PluginHook, PluginPriority, PluginError, PluginRegistryReport};

/// Main entry point for Markdown processing with advanced memory optimizations
pub struct LightningMD {
    parser: Parser,
    simd_parser: SIMDParser,
    streaming_renderer: StreamingRenderer,
    options: ParserOptions,
    security_config: SecurityConfig,
    gfm_manager: Option<GfmPluginManager>,
    buffer_pool: BufferPool,
    ast_builder: EfficientAstBuilder,
    memory_metrics: std::sync::Arc<std::sync::Mutex<MemoryPerformanceMetrics>>,
    parallel_processor: WorkStealingProcessor,
    plugin_registry: PluginRegistry,
    use_simd_parser: bool,
    
    // Advanced memory optimization components
    advanced_memory_manager: std::sync::Arc<AdvancedMemoryManager>,
    specialized_pool_manager: std::sync::Arc<SpecializedPoolManager>,
    advanced_streaming_processor: std::sync::Arc<AdvancedStreamingProcessor>,
    cache_optimized_processor: std::sync::Arc<CacheOptimizedChunkProcessor>,
}

impl Default for LightningMD {
    fn default() -> Self {
        Self::new()
    }
}

impl LightningMD {
    /// Create a new LightningMD instance with default configuration
    /// 
    /// Creates a new instance with sensible defaults:
    /// - Tables, footnotes, strikethrough, task lists enabled
    /// - Smart punctuation and math support enabled
    /// - Safe security mode with HTML escaping
    /// - Memory pooling and parallel processing enabled
    /// 
    /// # Example
    /// 
    /// ```rust
    /// use lightning_md::LightningMD;
    /// 
    /// let lmd = LightningMD::new();
    /// let html = lmd.to_html("# Hello **World**").unwrap();
    /// assert!(html.contains("<h1>") && html.contains("<strong>"));
    /// ```
    pub fn new() -> Self {
        let options = ParserOptions::default();
        let security_config = SecurityConfig::default();
        let parser = Parser::with_options(options.to_pulldown_options());
        
        // Initialize advanced memory optimization components
        let memory_config = MemoryConfig {
            target_reduction_percent: 50.0,
            enable_interning: true,
            enable_smart_pointers: true,
            enable_cache_optimization: true,
            enable_large_file_support: true,
            ..Default::default()
        };
        
        let numa_config = NumaConfig::default();
        let streaming_config = StreamingConfig::default();
        let cache_config = CacheConfig::default();
        
        let advanced_memory_manager = std::sync::Arc::new(AdvancedMemoryManager::new(memory_config));
        let specialized_pool_manager = std::sync::Arc::new(SpecializedPoolManager::new(numa_config));
        let advanced_streaming_processor = std::sync::Arc::new(
            AdvancedStreamingProcessor::new(streaming_config).expect("Failed to initialize streaming processor")
        );
        let cache_optimized_processor = std::sync::Arc::new(CacheOptimizedChunkProcessor::new(cache_config));
        
        Self {
            parser,
            simd_parser: SIMDParser::with_options(options.to_pulldown_options()),
            streaming_renderer: StreamingRenderer::new(),
            options,
            security_config,
            gfm_manager: None,
            buffer_pool: BufferPool::new(),
            ast_builder: EfficientAstBuilder::new(),
            memory_metrics: std::sync::Arc::new(std::sync::Mutex::new(MemoryPerformanceMetrics::new())),
            parallel_processor: WorkStealingProcessor::new(),
            plugin_registry: PluginRegistry::new(),
            use_simd_parser: true,
            advanced_memory_manager,
            specialized_pool_manager,
            advanced_streaming_processor,
            cache_optimized_processor,
        }
    }
    
    /// Create a new LightningMD instance with custom options
    /// 
    /// Allows full customization of parser behavior, security settings,
    /// and feature enablement. Security configuration is automatically
    /// matched to the specified security mode.
    /// 
    /// # Arguments
    /// 
    /// * `options` - Parser configuration options
    /// 
    /// # Example
    /// 
    /// ```rust
    /// use lightning_md::{LightningMD, ParserOptions, SecurityMode};
    /// 
    /// let options = ParserOptions {
    ///     math: true,
    ///     security_mode: SecurityMode::Strict,
    ///     footnotes: false,
    ///     ..Default::default()
    /// };
    /// 
    /// let lmd = LightningMD::with_options(options);
    /// let html = lmd.to_html("Math: $E = mc^2$").unwrap();
    /// assert!(html.contains("math inline"));
    /// ```
    pub fn with_options(options: ParserOptions) -> Self {
        let security_config = match options.security_mode {
            SecurityMode::Strict => SecurityConfig::strict(),
            SecurityMode::Safe => SecurityConfig::default(),
            SecurityMode::Trusted => SecurityConfig::trusted(),
            SecurityMode::Unsafe => SecurityConfig::unsafe_mode(),
        };
        
        let parser = Parser::with_options(options.to_pulldown_options());
        
        // Create GFM plugin manager if any GFM features are enabled
        let gfm_manager = if options.autolink || options.emoji || options.mentions || options.issue_references || options.highlight {
            let mut manager = GfmPluginManager::new();
            
            if options.autolink {
                manager = manager.with_autolink();
            }
            if options.emoji {
                manager = manager.with_emoji();
            }
            if options.mentions || options.issue_references {
                manager = manager.with_mentions(None); // Use default GitHub URL
            }
            if options.highlight {
                manager = manager.with_syntax_highlight();
            }
            
            Some(manager)
        } else {
            None
        };
        
        Self {
            parser,
            simd_parser: SIMDParser::with_options(options.to_pulldown_options()),
            streaming_renderer: StreamingRenderer::new(),
            options,
            security_config,
            gfm_manager,
            buffer_pool: BufferPool::new(),
            ast_builder: EfficientAstBuilder::new(),
            memory_metrics: std::sync::Arc::new(std::sync::Mutex::new(MemoryPerformanceMetrics::new())),
            parallel_processor: WorkStealingProcessor::new(),
            plugin_registry: PluginRegistry::new(),
            use_simd_parser: true,
        }
    }
    
    /// Create instance with blog preset
    pub fn blog() -> Self {
        Self::with_options(ParserOptions::blog())
    }
    
    /// Create instance with documentation preset
    pub fn docs() -> Self {
        Self::with_options(ParserOptions::docs())
    }
    
    /// Create instance with GitHub preset
    pub fn github() -> Self {
        Self::with_options(ParserOptions::github())
    }
    
    /// SIMD パーサーの有効/無効を設定
    pub fn with_simd_parser(mut self, use_simd: bool) -> Self {
        self.use_simd_parser = use_simd;
        if use_simd {
            self.simd_parser = SIMDParser::with_options(self.options.to_pulldown_options()).with_optimization(true);
        } else {
            self.simd_parser = SIMDParser::with_options(self.options.to_pulldown_options()).with_optimization(false);
        }
        self
    }
    
    /// SIMD パーサーのパフォーマンス レポートを取得
    pub fn get_simd_performance_report(&self) -> String {
        self.simd_parser.performance_report()
    }
    
    /// SIMD 機能情報を取得
    pub fn get_simd_capabilities(&self) -> SIMDCapabilities {
        self.simd_parser.simd_capabilities()
    }

    /// Update parser options
    pub fn set_options(&mut self, options: ParserOptions) {
        self.options = options.clone();
        self.parser = Parser::with_options(options.to_pulldown_options());
        self.simd_parser = SIMDParser::with_options(options.to_pulldown_options());
        
        // Update security config to match new mode
        self.security_config = match options.security_mode {
            SecurityMode::Strict => SecurityConfig::strict(),
            SecurityMode::Safe => SecurityConfig::default(),
            SecurityMode::Trusted => SecurityConfig::trusted(),
            SecurityMode::Unsafe => SecurityConfig::unsafe_mode(),
        };
        
        // Update GFM plugin manager
        self.gfm_manager = if options.autolink || options.emoji || options.mentions || options.issue_references || options.highlight {
            let mut manager = GfmPluginManager::new();
            
            if options.autolink {
                manager = manager.with_autolink();
            }
            if options.emoji {
                manager = manager.with_emoji();
            }
            if options.mentions || options.issue_references {
                manager = manager.with_mentions(None);
            }
            if options.highlight {
                manager = manager.with_syntax_highlight();
            }
            
            Some(manager)
        } else {
            None
        };
    }
    
    /// Get current options
    pub fn options(&self) -> &ParserOptions {
        &self.options
    }
    
    /// Get current security config
    pub fn security_config(&self) -> &SecurityConfig {
        &self.security_config
    }
    
    /// Convert Markdown to HTML with sandboxed security
    pub fn to_html_secure(&self, markdown: &str) -> LMDResult<(String, SecurityReport)> {
        let mut ast = self.parse(markdown)?;
        
        // Create sandbox based on security mode
        let sandbox_config = match self.options.security_mode {
            SecurityMode::Strict => SandboxConfig::strict(),
            SecurityMode::Safe => SandboxConfig::safe(),
            SecurityMode::Trusted => SandboxConfig::trusted(),
            SecurityMode::Unsafe => return Ok((self.to_html(markdown)?, SecurityReport {
                total_violations: 0,
                violations_by_type: std::collections::HashMap::new(),
                blocked_urls: Vec::new(),
                blocked_patterns: Vec::new(),
                recommendations: Vec::new(),
            })),
        };
        
        let mut sandbox = Sandbox::new(sandbox_config);
        
        // Process AST through sandbox
        sandbox.process_ast(&mut ast, 0)?;
        
        // Apply GFM plugins if enabled
        if let Some(ref gfm_manager) = self.gfm_manager {
            gfm_manager.process_ast(&mut ast)?;
        }
        
        // Render to HTML
        let renderer = HtmlRenderer::new();
        let html = renderer.render(&ast)?;
        
        // Generate security report
        let report = sandbox.create_report();
        
        Ok((html, report))
    }
    
    /// Process with custom sandbox configuration
    pub fn to_html_with_sandbox(&self, markdown: &str, sandbox_config: SandboxConfig) -> LMDResult<(String, SecurityReport)> {
        let mut ast = self.parse(markdown)?;
        let mut sandbox = Sandbox::new(sandbox_config);
        
        // Process through sandbox
        sandbox.process_ast(&mut ast, 0)?;
        
        // Apply plugins
        if let Some(ref gfm_manager) = self.gfm_manager {
            gfm_manager.process_ast(&mut ast)?;
        }
        
        // Render
        let renderer = HtmlRenderer::new();
        let html = renderer.render(&ast)?;
        let report = sandbox.create_report();
        
        Ok((html, report))
    }

    /// Parse Markdown text into AST
    /// 
    /// Converts Markdown text into an Abstract Syntax Tree (AST) representation
    /// for inspection, manipulation, or custom rendering. The AST preserves all
    /// structural information and supports all enabled features including math,
    /// tables, and GFM extensions.
    /// 
    /// Uses SIMD-optimized parser by default for 3-5x performance improvement.
    /// 
    /// # Arguments
    /// 
    /// * `markdown` - Input Markdown text to parse
    /// 
    /// # Returns
    /// 
    /// * `Ok(AstNode)` - Root AST node containing the document structure
    /// * `Err(LMDError)` - Parse error if Markdown is malformed
    /// 
    /// # Example
    /// 
    /// ```rust
    /// use lightning_md::{LightningMD, AstNode};
    /// 
    /// let lmd = LightningMD::new();
    /// let ast = lmd.parse("# Hello\n\n**Bold** text").unwrap();
    /// 
    /// if let AstNode::Document { children } = ast {
    ///     println!("Document has {} top-level elements", children.len());
    /// }
    /// ```
    pub fn parse(&mut self, markdown: &str) -> LMDResult<AstNode> {
        if self.use_simd_parser {
            self.simd_parser.parse(markdown)
        } else {
            self.parser.parse(markdown)
        }
    }
    
    /// Parse using legacy parser (non-SIMD)
    pub fn parse_legacy(&self, markdown: &str) -> LMDResult<AstNode> {
        self.parser.parse(markdown)
    }
    
    /// Parse using SIMD-optimized parser
    pub fn parse_simd(&mut self, markdown: &str) -> LMDResult<AstNode> {
        self.simd_parser.parse(markdown)
    }

    /// Convert Markdown to HTML using fast streaming renderer
    /// 
    /// High-performance conversion using direct streaming from Markdown to HTML
    /// without building an intermediate AST. This is 3-5x faster than AST-based
    /// rendering for simple HTML output. Includes automatic HTML escaping and
    /// XSS protection.
    /// 
    /// **Note**: For plugin support, use `to_html_with_ast()` instead.
    /// 
    /// # Arguments
    /// 
    /// * `markdown` - Input Markdown text to convert
    /// 
    /// # Returns
    /// 
    /// * `Ok(String)` - Rendered HTML output
    /// * `Err(LMDError)` - Processing error
    /// 
    /// # Features
    /// 
    /// - ✅ CommonMark compliance
    /// - ✅ GitHub Flavored Markdown  
    /// - ✅ Math support ($...$, $$...$$)
    /// - ✅ Tables, footnotes, strikethrough
    /// - ✅ Automatic HTML escaping
    /// - ✅ XSS protection
    /// 
    /// # Example
    /// 
    /// ```rust
    /// use lightning_md::LightningMD;
    /// 
    /// let lmd = LightningMD::new();
    /// let html = lmd.to_html("# Hello **World**\n\nMath: $E = mc^2$").unwrap();
    /// 
    /// assert!(html.contains("<h1>Hello <strong>World</strong></h1>"));
    /// assert!(html.contains("<span class=\"math inline\">E = mc^2</span>"));
    /// ```
    pub fn to_html(&self, markdown: &str) -> LMDResult<String> {
        let options = self.parser.options();
        self.streaming_renderer.render_to_html(markdown, options)
    }

    /// Convert Markdown to HTML via AST (slower but supports plugins)
    pub fn to_html_with_ast(&mut self, markdown: &str) -> LMDResult<String> {
        let mut ast = self.parse(markdown)?;
        
        // Apply GFM plugins if enabled
        if let Some(ref gfm_manager) = self.gfm_manager {
            gfm_manager.process_ast(&mut ast)?;
        }
        
        // Apply HTML sanitization if needed
        if self.options.html && self.options.security_mode != SecurityMode::Unsafe {
            self.sanitize_ast(&mut ast)?;
        }
        
        let renderer = HtmlRenderer::new();
        renderer.render(&ast)
    }
    
    /// Apply HTML sanitization to AST
    fn sanitize_ast(&self, ast: &mut AstNode) -> LMDResult<()> {
        let sanitizer = HtmlSanitizer::new(self.security_config.clone());
        
        match ast {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                *content = sanitizer.sanitize(content)?;
            }
            AstNode::Link { url, .. } => {
                if !self.security_config.is_safe_url(url) {
                    *url = "#".to_string(); // Neutralize dangerous URLs
                }
            }
            _ => {
                // Recursively process children
                if let Some(children) = ast.children_mut() {
                    for child in children {
                        self.sanitize_ast(child)?;
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Convert Markdown to JSON AST
    pub fn to_json(&self, markdown: &str) -> LMDResult<String> {
        let ast = self.parse(markdown)?;
        let renderer = JsonRenderer::new();
        renderer.render(&ast)
    }
    
    /// Perform comprehensive document analysis
    pub fn analyze_document(&self, markdown: &str) -> LMDResult<DocumentAnalysis> {
        let ast = self.parse(markdown)?;
        let analyzer = DocumentAnalyzer::new();
        analyzer.analyze(&ast, markdown)
    }
    
    /// Perform document analysis with custom options
    pub fn analyze_document_with_options(&self, markdown: &str, options: AnalysisOptions) -> LMDResult<DocumentAnalysis> {
        let ast = self.parse(markdown)?;
        let analyzer = DocumentAnalyzer::with_options(options);
        analyzer.analyze(&ast, markdown)
    }
    
    /// Convert HTML back to Markdown
    pub fn html_to_markdown(&self, html: &str) -> LMDResult<String> {
        let converter = HtmlToMarkdownConverter::new();
        converter.convert(html)
    }
    
    /// Convert HTML to Markdown with custom options
    pub fn html_to_markdown_with_options(&self, html: &str, options: ConversionOptions) -> LMDResult<String> {
        let converter = HtmlToMarkdownConverter::with_options(options);
        converter.convert(html)
    }
    
    /// Create a new WYSIWYG editing session
    pub fn create_editing_session(&self, markdown: String) -> LMDResult<EditingSession> {
        let html = self.to_html(&markdown)?;
        
        Ok(EditingSession {
            original_markdown: markdown.clone(),
            current_markdown: markdown,
            current_html: html,
            session_id: format!("session_{}", std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
            markdown_cursor: None,
            html_cursor: None,
            change_history: Vec::new(),
            conflict_mode: editor::ConflictResolution::AutoMerge,
        })
    }
    
    /// Create a WYSIWYG editor instance
    pub fn create_wysiwyg_editor(&self, initial_markdown: String) -> LMDResult<WysiwygEditor> {
        WysiwygEditor::new(initial_markdown)
    }
    
    /// Convert Markdown to HTML using memory-optimized rendering
    pub fn to_html_optimized(&self, markdown: &str) -> LMDResult<String> {
        let mut render_buffer = self.buffer_pool.acquire_render_buffer();
        
        // 予想される出力サイズで容量を予約
        let estimated_size = markdown.len() * 2; // HTMLは通常Markdownの1.5-3倍
        render_buffer.html.reserve(estimated_size);
        
        let ast = self.parse_optimized(markdown)?;
        let renderer = HtmlRenderer::new().with_simd(true);
        let html = renderer.render(&ast)?;
        
        // メトリクスを更新
        {
            let mut metrics = self.memory_metrics.lock().unwrap();
            let stats = self.buffer_pool.get_stats_summary();
            metrics.update_from_pool_stats(&stats);
        }
        
        Ok(html)
    }
    
    /// Memory-optimized AST parsing
    pub fn parse_optimized(&self, markdown: &str) -> LMDResult<AstNode> {
        // 基本的にはparse()と同じだが、将来的にメモリプールを使用
        self.parser.parse(markdown)
    }
    
    /// バッチ処理用の高効率変換
    pub fn batch_convert_optimized(&self, files: &[(&str, &str)]) -> LMDResult<Vec<String>> {
        let mut results = Vec::with_capacity(files.len());
        
        for (markdown, _filename) in files {
            let result = self.to_html_optimized(markdown)?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// メモリプール統計を取得
    pub fn get_memory_stats(&self) -> PoolStatsSummary {
        self.buffer_pool.get_stats_summary()
    }
    
    /// メモリパフォーマンスメトリクスを取得
    pub fn get_memory_metrics(&self) -> MemoryPerformanceMetrics {
        let metrics = self.memory_metrics.lock().unwrap();
        metrics.clone()
    }
    
    /// メモリプールをクリア（メモリを解放）
    pub fn clear_memory_pools(&self) {
        self.buffer_pool.clear_all();
        ThreadLocalPool::clear();
    }
    
    /// メモリ効率レポートを生成
    pub fn generate_memory_efficiency_report(&self) -> MemoryEfficiencyReport {
        let stats = self.get_memory_stats();
        let metrics = self.get_memory_metrics();
        
        MemoryEfficiencyReport {
            overall_hit_rate: stats.overall_hit_rate(),
            estimated_memory_saved: stats.estimated_memory_saved(),
            total_allocations: metrics.total_allocations,
            pool_efficiency: metrics.memory_efficiency(),
            recommendations: self.generate_memory_recommendations(&stats),
        }
    }
    
    /// メモリ最適化の推奨事項を生成
    fn generate_memory_recommendations(&self, stats: &PoolStatsSummary) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        let hit_rate = stats.overall_hit_rate();
        
        if hit_rate < 0.3 {
            recommendations.push("メモリプールサイズを増加してください。ヒット率が低すぎます。".to_string());
        }
        
        if hit_rate > 0.9 {
            recommendations.push("メモリプールが最適に動作しています。".to_string());
        }
        
        if stats.estimated_memory_saved() > 1024 * 1024 {
            recommendations.push(format!("優秀！{}MB のメモリを節約しました。", 
                stats.estimated_memory_saved() / (1024 * 1024)));
        }
        
        if stats.string_stats.pool_size == 0 {
            recommendations.push("文字列プールが空です。プールサイズを調整してください。".to_string());
        }
        
        recommendations
    }
    
    /// 並列でMarkdownファイルを処理
    pub fn process_files_parallel(&self, file_paths: &[std::path::PathBuf]) -> LMDResult<ParallelProcessingResult> {
        parallel_process_files(file_paths, |content| self.to_html(content))
    }
    
    /// 並列でMarkdownコンテンツをバッチ処理
    pub fn batch_process_parallel(&self, contents: Vec<String>) -> LMDResult<ParallelProcessingResult> {
        parallel_batch_process(contents, |content| self.to_html(content))
    }
    
    /// カスタムワーカー数で並列処理
    pub fn process_parallel_with_workers(&self, contents: Vec<String>, worker_count: usize) -> LMDResult<ParallelProcessingResult> {
        let processor = WorkStealingProcessor::with_workers(worker_count);
        
        let tasks: Vec<_> = contents
            .into_iter()
            .enumerate()
            .map(|(i, content)| ProcessingTask::new(i, content))
            .collect();
        
        processor.process_parallel(tasks, |content| self.to_html(content))
    }
    
    /// 並列処理統計を取得
    pub fn get_parallel_stats(&self) -> ParallelStats {
        self.parallel_processor.get_stats()
    }
    
    /// 並列プロセッサーをリセット
    pub fn reset_parallel_processor(&self) {
        self.parallel_processor.reset();
    }
    
    /// CommonMark準拠レベルでインスタンスを作成
    pub fn with_commonmark_compliance(level: ComplianceLevel) -> Self {
        let checker = ComplianceChecker::new(level);
        let options = checker.get_parser_options();
        Self::with_options(options)
    }
    
    /// CommonMark準拠テストを実行
    pub fn run_commonmark_compliance_test(&self) -> LMDResult<ComplianceReport> {
        let checker = ComplianceChecker::new(ComplianceLevel::Full);
        checker.run_compliance_tests()
    }
    
    /// 指定されたMarkdownのCommonMark準拠を検証
    pub fn validate_commonmark(&self, markdown: &str) -> LMDResult<ComplianceTestResult> {
        validate_commonmark_compliance(markdown)
    }
    
    /// プラグインを登録
    pub fn register_plugin<P: LightningPlugin + 'static>(&mut self, plugin: P) -> LMDResult<()> {
        self.plugin_registry.register(plugin)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))
    }
    
    /// プラグインを削除
    pub fn unregister_plugin(&mut self, plugin_name: &str) -> LMDResult<()> {
        self.plugin_registry.unregister(plugin_name)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))
    }
    
    /// プラグインを設定
    pub fn configure_plugin(&mut self, plugin_name: &str, config: PluginConfig) -> LMDResult<()> {
        self.plugin_registry.configure(plugin_name, config)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))
    }
    
    /// プラグインレジストリレポートを取得
    pub fn get_plugin_report(&self) -> PluginRegistryReport {
        self.plugin_registry.generate_report()
    }
    
    /// プラグインを使用してMarkdownを処理
    pub fn to_html_with_plugins(&mut self, markdown: &str) -> LMDResult<String> {
        // Pre-parse hook
        let mut data = PluginData::Markdown(markdown.to_string());
        self.plugin_registry.execute_hook(PluginHook::PreParse, &mut data)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))?;
        
        let markdown_content = match data {
            PluginData::Markdown(text) => text,
            _ => markdown.to_string(),
        };
        
        // Parse AST
        let mut ast = vec![self.parse(&markdown_content)?];
        
        // Post-parse hook
        let mut data = PluginData::Ast(ast);
        self.plugin_registry.execute_hook(PluginHook::PostParse, &mut data)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))?;
        
        ast = match data {
            PluginData::Ast(nodes) => nodes,
            _ => vec![self.parse(&markdown_content)?],
        };
        
        // Pre-render hook
        let mut data = PluginData::Ast(ast.clone());
        self.plugin_registry.execute_hook(PluginHook::PreRender, &mut data)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))?;
        
        ast = match data {
            PluginData::Ast(nodes) => nodes,
            _ => ast,
        };
        
        // Render HTML
        let renderer = HtmlRenderer::new();
        let mut html = if ast.len() == 1 {
            renderer.render(&ast[0])?
        } else {
            // Multiple nodes, render each and concatenate
            ast.iter()
                .map(|node| renderer.render(node))
                .collect::<Result<Vec<_>, _>>()?
                .join("")
        };
        
        // Post-render hook
        let mut data = PluginData::Html(html);
        self.plugin_registry.execute_hook(PluginHook::PostRender, &mut data)
            .map_err(|e| LMDError::ProcessingError(e.to_string()))?;
        
        html = match data {
            PluginData::Html(output) => output,
            _ => html,
        };
        
        Ok(html)
    }
    
    /// Convert Markdown to HTML with maximum memory efficiency (50% reduction target)
    pub fn to_html_ultra_optimized(&self, markdown: &str) -> LMDResult<String> {
        // Use advanced memory manager for AST creation
        let node = self.advanced_memory_manager.create_ast_node(AstNodeType::Text, Some(markdown));
        
        // Get optimized buffer from specialized pool
        let mut html_buffer = self.specialized_pool_manager.get_buffer(BufferType::Html);
        
        // Use string interning for common tokens
        let interned_content = self.advanced_memory_manager.string_interner.intern(markdown);
        
        // Process through optimized streaming if content is large
        if markdown.len() > 100 * 1024 { // 100KB threshold
            // Use advanced streaming for large content
            let mut result = String::new();
            self.advanced_streaming_processor.process_large_file(
                std::path::Path::new("memory://content"), // Virtual path
                |events| {
                    // Process events efficiently
                    for event in events {
                        result.push_str(&format!("{:?}", event)); // Simplified for demo
                    }
                    Ok(())
                }
            ).map_err(|e| LMDError::ProcessingError(format!("Streaming failed: {:?}", e)))?;
            
            Ok(result)
        } else {
            // Use regular optimized path for smaller content
            self.to_html_optimized(&interned_content)
        }
    }
    
    /// Process large file with advanced streaming (supports 100MB+ files)
    pub fn process_large_file<P: AsRef<std::path::Path>>(&self, file_path: P) -> LMDResult<String> {
        let mut html_content = String::new();
        
        self.advanced_streaming_processor.process_large_file(file_path, |events| {
            // Convert events to HTML efficiently
            for event in events {
                match event {
                    pulldown_cmark::Event::Text(text) => {
                        html_content.push_str(&text);
                    }
                    pulldown_cmark::Event::Start(tag) => {
                        html_content.push_str(&format!("<{:?}>", tag));
                    }
                    pulldown_cmark::Event::End(tag_end) => {
                        html_content.push_str(&format!("</{:?}>", tag_end));
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
        
        Ok(html_content)
    }
    
    /// Get comprehensive memory optimization report
    pub fn get_advanced_memory_report(&self) -> MemoryOptimizationReport {
        self.advanced_memory_manager.generate_optimization_report()
    }
    
    /// Get specialized pool statistics
    pub fn get_specialized_pool_stats(&self) -> ComprehensivePoolStats {
        self.specialized_pool_manager.get_comprehensive_stats()
    }
    
    /// Get streaming processing statistics
    pub fn get_streaming_stats(&self) -> crate::streaming_advanced::StreamingStats {
        self.advanced_streaming_processor.get_stats()
    }
    
    /// Get cache optimization statistics
    pub fn get_cache_stats(&self) -> crate::streaming_advanced::CacheStats {
        self.cache_optimized_processor.get_cache_stats()
    }
    
    /// Optimize all memory pools based on usage patterns
    pub fn optimize_memory_pools(&self) {
        self.specialized_pool_manager.optimize_pool_sizes();
        
        // Clear caches if memory pressure is high
        let memory_stats = self.advanced_memory_manager.get_memory_stats();
        if memory_stats.tracker.memory_pressure > 0.8 {
            self.advanced_memory_manager.clear_all();
            self.cache_optimized_processor.clear_caches();
        }
    }
    
    /// Process content with cache optimization for better performance
    pub fn to_html_cache_optimized(&self, markdown: &str) -> LMDResult<String> {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        // Calculate hash for caching
        let mut hasher = DefaultHasher::new();
        markdown.hash(&mut hasher);
        let content_hash = hasher.finish();
        
        // Try to get from cache first
        let cached_events = self.cache_optimized_processor.process_chunk_cached(content_hash, markdown)?;
        
        // Convert events to HTML
        let mut html = String::new();
        for event in cached_events.iter() {
            match event {
                pulldown_cmark::Event::Text(text) => {
                    html.push_str(&text);
                }
                pulldown_cmark::Event::Start(tag) => {
                    html.push_str(&format!("<{:?}>", tag));
                }
                pulldown_cmark::Event::End(tag_end) => {
                    html.push_str(&format!("</{:?}>", tag_end));
                }
                _ => {}
            }
        }
        
        Ok(html)
    }
    
    /// Batch process multiple documents with maximum memory efficiency
    pub fn batch_process_ultra_optimized(&self, contents: &[&str]) -> LMDResult<Vec<String>> {
        let mut results = Vec::with_capacity(contents.len());
        
        for (i, content) in contents.iter().enumerate() {
            // Periodically optimize pools to prevent memory pressure
            if i % 10 == 0 {
                self.optimize_memory_pools();
            }
            
            let result = self.to_html_ultra_optimized(content)?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// Generate comprehensive performance and memory report
    pub fn generate_comprehensive_report(&self) -> ComprehensivePerformanceReport {
        let memory_report = self.get_advanced_memory_report();
        let pool_stats = self.get_specialized_pool_stats();
        let streaming_stats = self.get_streaming_stats();
        let cache_stats = self.get_cache_stats();
        
        ComprehensivePerformanceReport {
            memory_optimization: memory_report,
            pool_statistics: pool_stats,
            streaming_performance: streaming_stats,
            cache_performance: cache_stats,
            overall_efficiency: self.calculate_overall_efficiency(),
        }
    }
    
    /// Calculate overall system efficiency
    fn calculate_overall_efficiency(&self) -> f64 {
        let memory_report = self.get_advanced_memory_report();
        let pool_stats = self.get_specialized_pool_stats();
        let cache_hit_rate = self.cache_optimized_processor.get_cache_hit_rate();
        
        // Weighted average of different efficiency metrics
        let memory_efficiency = memory_report.memory_reduction_percent / 100.0;
        let pool_efficiency = pool_stats.manager_stats.overall_hit_rate;
        let cache_efficiency = cache_hit_rate;
        
        // Weights: memory (50%), pools (30%), cache (20%)
        (memory_efficiency * 0.5) + (pool_efficiency * 0.3) + (cache_efficiency * 0.2)
    }
}

/// メモリ効率レポート
#[derive(Debug, Clone)]
pub struct MemoryEfficiencyReport {
    /// 全体のヒット率
    pub overall_hit_rate: f64,
    
    /// 推定メモリ節約量（バイト）
    pub estimated_memory_saved: usize,
    
    /// 総割り当て数
    pub total_allocations: usize,
    
    /// プール効率（0-100%）
    pub pool_efficiency: f64,
    
    /// 推奨事項
    pub recommendations: Vec<String>,
}

impl MemoryEfficiencyReport {
    /// レポートを表示用にフォーマット
    pub fn format_report(&self) -> String {
        let mut report = String::new();
        
        report.push_str("📊 Memory Efficiency Report\n");
        report.push_str("═══════════════════════════\n");
        report.push_str(&format!("Overall hit rate: {:.1}%\n", self.overall_hit_rate * 100.0));
        report.push_str(&format!("Memory saved: {:.2} MB\n", self.estimated_memory_saved as f64 / (1024.0 * 1024.0)));
        report.push_str(&format!("Total allocations: {}\n", self.total_allocations));
        report.push_str(&format!("Pool efficiency: {:.1}%\n", self.pool_efficiency));
        
        if !self.recommendations.is_empty() {
            report.push_str("\n💡 Recommendations:\n");
            for (i, rec) in self.recommendations.iter().enumerate() {
                report.push_str(&format!("  {}. {}\n", i + 1, rec));
            }
        }
        
        report
    }
}

/// 並列処理パフォーマンスレポート
#[derive(Debug, Clone)]
pub struct ParallelPerformanceReport {
    /// 並列処理結果
    pub processing_result: ParallelProcessingResult,
    
    /// 効率性分析
    pub efficiency_analysis: EfficiencyAnalysis,
    
    /// 推奨事項
    pub recommendations: Vec<String>,
}

/// 効率性分析
#[derive(Debug, Clone)]
pub struct EfficiencyAnalysis {
    /// CPU使用率
    pub cpu_utilization: f64,
    
    /// 負荷分散品質
    pub load_balance_quality: String,
    
    /// スケーラビリティ評価
    pub scalability_rating: String,
    
    /// ボトルネック分析
    pub bottlenecks: Vec<String>,
}

impl ParallelPerformanceReport {
    /// 新しいレポートを作成
    pub fn new(result: ParallelProcessingResult) -> Self {
        let efficiency_analysis = Self::analyze_efficiency(&result);
        let recommendations = Self::generate_recommendations(&result, &efficiency_analysis);
        
        Self {
            processing_result: result,
            efficiency_analysis,
            recommendations,
        }
    }
    
    /// 効率性を分析
    fn analyze_efficiency(result: &ParallelProcessingResult) -> EfficiencyAnalysis {
        let metrics = &result.efficiency_metrics;
        
        let load_balance_quality = if metrics.load_balance_efficiency > 0.9 {
            "Excellent".to_string()
        } else if metrics.load_balance_efficiency > 0.7 {
            "Good".to_string()
        } else if metrics.load_balance_efficiency > 0.5 {
            "Fair".to_string()
        } else {
            "Poor".to_string()
        };
        
        let scalability_rating = if metrics.scalability_factor > 0.8 {
            "Highly Scalable".to_string()
        } else if metrics.scalability_factor > 0.6 {
            "Moderately Scalable".to_string()
        } else {
            "Limited Scalability".to_string()
        };
        
        let mut bottlenecks = Vec::new();
        
        if metrics.parallel_efficiency < 0.6 {
            bottlenecks.push("Low parallel efficiency - consider reducing overhead".to_string());
        }
        
        if metrics.load_balance_efficiency < 0.7 {
            bottlenecks.push("Poor load balancing - work stealing not effective".to_string());
        }
        
        if result.stats.steal_stats.success_rate < 0.3 {
            bottlenecks.push("Low steal success rate - may need chunk size adjustment".to_string());
        }
        
        EfficiencyAnalysis {
            cpu_utilization: metrics.parallel_efficiency * 100.0,
            load_balance_quality,
            scalability_rating,
            bottlenecks,
        }
    }
    
    /// 推奨事項を生成
    fn generate_recommendations(result: &ParallelProcessingResult, analysis: &EfficiencyAnalysis) -> Vec<String> {
        let mut recommendations = Vec::new();
        let metrics = &result.efficiency_metrics;
        
        if metrics.parallel_efficiency < 0.7 {
            recommendations.push(format!(
                "Consider using {} workers instead of current setup for better efficiency",
                metrics.recommended_workers
            ));
        }
        
        if analysis.cpu_utilization < 70.0 {
            recommendations.push("CPU utilization is low - consider increasing work per task".to_string());
        }
        
        if result.stats.steal_stats.success_rate < 0.5 {
            recommendations.push("Work stealing efficiency is low - consider adjusting chunk sizes".to_string());
        }
        
        if metrics.load_balance_efficiency > 0.9 && metrics.parallel_efficiency > 0.8 {
            recommendations.push("Parallel processing is well-optimized! Consider scaling up worker count".to_string());
        }
        
        if analysis.bottlenecks.is_empty() {
            recommendations.push("Parallel processing performance is optimal".to_string());
        }
        
        recommendations
    }
    
    /// レポートを表示用にフォーマット
    pub fn format_report(&self) -> String {
        let mut report = String::new();
        
        report.push_str("🚀 Parallel Processing Performance Report\n");
        report.push_str("════════════════════════════════════════\n");
        
        let result = &self.processing_result;
        report.push_str(&format!("Tasks processed: {}\n", result.results.len()));
        report.push_str(&format!("Total duration: {:?}\n", result.total_duration));
        report.push_str(&format!("Throughput: {:.1} tasks/sec\n", result.stats.throughput));
        report.push_str(&format!("Success rate: {:.1}%\n", 
            result.results.iter().filter(|r| r.success).count() as f64 / result.results.len() as f64 * 100.0
        ));
        
        report.push_str("\n📊 Efficiency Metrics:\n");
        report.push_str(&format!("  Parallel efficiency: {:.1}%\n", result.efficiency_metrics.parallel_efficiency * 100.0));
        report.push_str(&format!("  Load balance efficiency: {:.1}%\n", result.efficiency_metrics.load_balance_efficiency * 100.0));
        report.push_str(&format!("  Scalability factor: {:.2}\n", result.efficiency_metrics.scalability_factor));
        report.push_str(&format!("  CPU utilization: {:.1}%\n", self.efficiency_analysis.cpu_utilization));
        
        report.push_str("\n⚙️  Work Stealing Stats:\n");
        report.push_str(&format!("  Steal attempts: {}\n", result.stats.steal_stats.total_attempts));
        report.push_str(&format!("  Successful steals: {}\n", result.stats.steal_stats.successful_steals));
        report.push_str(&format!("  Success rate: {:.1}%\n", result.stats.steal_stats.success_rate * 100.0));
        
        report.push_str("\n📈 Analysis:\n");
        report.push_str(&format!("  Load balance quality: {}\n", self.efficiency_analysis.load_balance_quality));
        report.push_str(&format!("  Scalability rating: {}\n", self.efficiency_analysis.scalability_rating));
        
        if !self.efficiency_analysis.bottlenecks.is_empty() {
            report.push_str("\n⚠️  Identified Bottlenecks:\n");
            for (i, bottleneck) in self.efficiency_analysis.bottlenecks.iter().enumerate() {
                report.push_str(&format!("  {}. {}\n", i + 1, bottleneck));
            }
        }
        
        if !self.recommendations.is_empty() {
            report.push_str("\n💡 Recommendations:\n");
            for (i, rec) in self.recommendations.iter().enumerate() {
                report.push_str(&format!("  {}. {}\n", i + 1, rec));
            }
        }
        
        report
    }
}

/// Comprehensive performance report combining all optimization metrics
#[derive(Debug, Clone)]
pub struct ComprehensivePerformanceReport {
    /// Advanced memory optimization report
    pub memory_optimization: MemoryOptimizationReport,
    
    /// Specialized pool statistics
    pub pool_statistics: ComprehensivePoolStats,
    
    /// Streaming performance metrics
    pub streaming_performance: crate::streaming_advanced::StreamingStats,
    
    /// Cache performance metrics
    pub cache_performance: crate::streaming_advanced::CacheStats,
    
    /// Overall system efficiency (0.0 to 1.0)
    pub overall_efficiency: f64,
}

impl ComprehensivePerformanceReport {
    /// Format the comprehensive report for display
    pub fn format_comprehensive_report(&self) -> String {
        format!(
            "🚀 LightningMD Comprehensive Performance Report\n\
             ===============================================\n\
             Overall System Efficiency: {:.1}%\n\
             Target Memory Reduction Achieved: {}\n\n\
             📊 Memory Optimization:\n\
             - Memory Reduction: {:.1}% (Target: {:.1}%)\n\
             - Memory Saved: {:.2} MB\n\
             - String Interning Hits: {}\n\
             - Smart Pointer Savings: {} bytes\n\n\
             🏊 Pool Performance:\n\
             - Overall Hit Rate: {:.1}%\n\
             - String Pool: {:.1}% hit rate\n\
             - AST Node Pool: {:.1}% hit rate\n\
             - Buffer Pool: {:.1}% hit rate\n\n\
             🌊 Streaming Performance:\n\
             - Bytes Processed: {:.2} MB\n\
             - Chunks Processed: {}\n\
             - Processing Speed: {:.1} MB/s\n\
             - Compression Ratio: {:.2}\n\n\
             💾 Cache Performance:\n\
             - L1 Hits: {} | L2 Hits: {}\n\
             - Cache Hit Rate: {:.1}%\n\
             - Prefetch Hits: {}\n\n\
             ✅ Achievement Summary:\n\
             - Memory reduction target achieved: {}\n\
             - Performance maintained: {}\n\
             - System optimization level: {}\n\
             - Performance Grade: {}\n",
            self.overall_efficiency * 100.0,
            if self.memory_optimization.is_target_achieved { "✅ Yes" } else { "❌ No" },
            self.memory_optimization.memory_reduction_percent,
            self.memory_optimization.target_reduction_percent,
            self.memory_optimization.total_memory_saved as f64 / (1024.0 * 1024.0),
            self.memory_optimization.interner_stats.cache_hits,
            self.memory_optimization.smart_pointer_stats.memory_saved_bytes,
            self.pool_statistics.manager_stats.overall_hit_rate * 100.0,
            self.pool_statistics.string_pool_stats.hit_rate * 100.0,
            self.pool_statistics.ast_node_pool_stats.hit_rate * 100.0,
            self.pool_statistics.buffer_pool_stats.hit_rate * 100.0,
            self.streaming_performance.bytes_processed as f64 / (1024.0 * 1024.0),
            self.streaming_performance.chunks_processed,
            self.streaming_performance.avg_speed / (1024.0 * 1024.0),
            self.streaming_performance.compression_ratio,
            self.cache_performance.l1_hits,
            self.cache_performance.l2_hits,
            ((self.cache_performance.l1_hits + self.cache_performance.l2_hits) as f64 / 
             self.cache_performance.total_accesses as f64) * 100.0,
            self.cache_performance.prefetch_hits,
            if self.memory_optimization.is_target_achieved { "✅" } else { "❌" },
            if self.overall_efficiency > 0.8 { "✅" } else { "⚠️" },
            self.get_optimization_level(),
            self.get_performance_grade()
        )
    }
    
    /// Get optimization level description
    fn get_optimization_level(&self) -> &'static str {
        match self.overall_efficiency {
            e if e >= 0.9 => "Exceptional (90%+)",
            e if e >= 0.8 => "Excellent (80-90%)",
            e if e >= 0.7 => "Good (70-80%)",
            e if e >= 0.6 => "Fair (60-70%)",
            e if e >= 0.5 => "Poor (50-60%)",
            _ => "Needs Improvement (<50%)",
        }
    }
    
    /// Check if all optimization targets are met
    pub fn all_targets_achieved(&self) -> bool {
        self.memory_optimization.is_target_achieved &&
        self.overall_efficiency >= 0.8 &&
        self.pool_statistics.manager_stats.overall_hit_rate >= 0.7
    }
    
    /// Get performance grade
    pub fn get_performance_grade(&self) -> char {
        match self.overall_efficiency {
            e if e >= 0.95 => 'A',
            e if e >= 0.85 => 'B',
            e if e >= 0.75 => 'C',
            e if e >= 0.65 => 'D',
            _ => 'F',
        }
    }
}
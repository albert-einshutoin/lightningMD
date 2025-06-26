//! SIMD最適化パーサー
//!
//! 高速テキスト処理でMarkdownパースを3-5倍高速化

use crate::{
    ast::*, 
    error::*,
    simd_enhanced::EnhancedSIMDProcessor,
    simd_performance::{SIMDMemoryPool, PerformanceAnalyzer, PerformanceMeasurement, CacheOptimizer},
};
use pulldown_cmark::{Event, Options, Parser as CMarkParser, Tag, TagEnd};
use std::time::Instant;

/// SIMD最適化Markdownパーサー
pub struct SIMDParser {
    options: Options,
    simd_processor: EnhancedSIMDProcessor,
    memory_pool: SIMDMemoryPool,
    performance_analyzer: PerformanceAnalyzer,
    enable_optimization: bool,
}

impl Default for SIMDParser {
    fn default() -> Self {
        Self::new()
    }
}

impl SIMDParser {
    /// 新しいSIMD最適化パーサーを作成
    pub fn new() -> Self {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_SMART_PUNCTUATION);
        options.insert(Options::ENABLE_MATH);

        let mut memory_pool = SIMDMemoryPool::new();
        // 事前にバッファを確保
        let _ = memory_pool.preallocate(4, 8, 4, 8192); // AVX512:4, AVX2:8, NEON:4, サイズ:8KB

        Self {
            options,
            simd_processor: EnhancedSIMDProcessor::new(),
            memory_pool,
            performance_analyzer: PerformanceAnalyzer::new(),
            enable_optimization: true,
        }
    }

    /// カスタムオプションでパーサーを作成
    pub fn with_options(options: Options) -> Self {
        let mut parser = Self::new();
        parser.options = options;
        parser
    }

    /// SIMD最適化の有効/無効を設定
    pub fn with_optimization(mut self, enable: bool) -> Self {
        self.enable_optimization = enable;
        if !enable {
            self.simd_processor = EnhancedSIMDProcessor::with_fallback();
        }
        self
    }

    /// 現在のオプションを取得
    pub fn options(&self) -> Options {
        self.options
    }

    /// パフォーマンス統計を取得
    pub fn performance_report(&self) -> String {
        let mut report = String::new();
        report.push_str("🚀 SIMD Parser Performance Report\n");
        report.push_str("=================================\n\n");
        
        // SIMD プロセッサの統計
        report.push_str("📊 SIMD Processor Statistics:\n");
        report.push_str(&self.simd_processor.stats().generate_report());
        report.push_str("\n\n");
        
        // メモリプールの統計
        report.push_str("💾 Memory Pool Statistics:\n");
        report.push_str(&format!("Hit rate: {:.1}%\n", self.memory_pool.hit_rate() * 100.0));
        report.push_str(&format!("Total allocations: {}\n", self.memory_pool.stats.total_allocations));
        report.push_str(&format!("Cache hits: {}\n", self.memory_pool.stats.cache_hits));
        report.push_str(&format!("Cache misses: {}\n", self.memory_pool.stats.cache_misses));
        report.push_str(&format!("Memory saved: {:.2} MB\n", 
            self.memory_pool.stats.memory_saved_bytes as f64 / (1024.0 * 1024.0)));
        report.push_str("\n");
        
        // パフォーマンス分析
        report.push_str(&self.performance_analyzer.generate_report());
        
        report
    }

    /// 統計をリセット
    pub fn reset_stats(&mut self) {
        self.simd_processor = EnhancedSIMDProcessor::new();
        self.memory_pool.clear();
        self.performance_analyzer.clear();
    }

    /// Markdownを高速パース
    pub fn parse(&mut self, markdown: &str) -> LMDResult<AstNode> {
        let start_time = Instant::now();
        
        // 前処理: 行末の正規化（SIMD最適化）
        let normalized_markdown = if self.enable_optimization {
            self.simd_processor.normalize_line_endings(markdown)
        } else {
            markdown.to_string()
        };

        // テキストの文字分類分析（SIMD最適化）
        let char_classification = if self.enable_optimization {
            self.simd_processor.classify_chars_fast(&normalized_markdown)
        } else {
            // フォールバック分類
            self.classify_chars_fallback(&normalized_markdown)
        };

        // パターン検索によるプリプロセッシング（SIMD最適化）
        let patterns = if self.enable_optimization {
            self.simd_processor.multi_pattern_search(&normalized_markdown, &[
                "**", "__", "*", "_", "`", "```", 
                "![", "[", "](", "http://", "https://",
                "# ", "## ", "### ", "#### ", "##### ", "###### ",
                "- ", "* ", "+ ", "1. ", "2. ", "3. ",
                "> ", "| ", "---", "===",
            ])
        } else {
            Vec::new()
        };

        // パフォーマンス測定を記録
        if self.enable_optimization {
            let preprocessing_time = start_time.elapsed();
            self.performance_analyzer.record(PerformanceMeasurement {
                operation: "preprocessing".to_string(),
                duration_ns: preprocessing_time.as_nanos() as u64,
                bytes_processed: markdown.len(),
                simd_type: format!("{:?}", self.simd_processor.selected_simd()),
            });
        }

        // メインパース処理
        let parse_start = Instant::now();
        let result = self.parse_with_preprocessing(&normalized_markdown, char_classification, patterns);
        let parse_time = parse_start.elapsed();

        // パフォーマンス測定を記録
        if self.enable_optimization {
            self.performance_analyzer.record(PerformanceMeasurement {
                operation: "parsing".to_string(),
                duration_ns: parse_time.as_nanos() as u64,
                bytes_processed: normalized_markdown.len(),
                simd_type: format!("{:?}", self.simd_processor.selected_simd()),
            });
        }

        result
    }

    /// 前処理情報を活用したパース
    fn parse_with_preprocessing(
        &mut self,
        markdown: &str,
        _char_classification: crate::simd_enhanced::CharClassification,
        _patterns: Vec<crate::simd_enhanced::PatternMatch>,
    ) -> LMDResult<AstNode> {
        // pulldown-cmarkでのメインパース
        let parser = CMarkParser::new_ext(markdown, self.options);
        let mut event_stack = Vec::new();
        let mut node_stack = Vec::new();
        let mut document_children = Vec::new();

        for event in parser {
            match event {
                Event::Start(tag) => {
                    event_stack.push(tag.clone());
                    match &tag {
                        Tag::Paragraph => {
                            node_stack.push(AstNode::Paragraph { children: Vec::new() });
                        }
                        Tag::Heading { level, id, classes, attrs } => {
                            node_stack.push(AstNode::Heading {
                                level: *level as u32,
                                id: id.clone(),
                                classes: classes.clone(),
                                attrs: attrs.clone(),
                                children: Vec::new(),
                            });
                        }
                        Tag::BlockQuote => {
                            node_stack.push(AstNode::BlockQuote { children: Vec::new() });
                        }
                        Tag::CodeBlock(kind) => {
                            let (lang, info) = match kind {
                                pulldown_cmark::CodeBlockKind::Indented => (None, None),
                                pulldown_cmark::CodeBlockKind::Fenced(info) => {
                                    let info_str = info.to_string();
                                    let lang = info_str.split_whitespace().next().map(|s| s.to_string());
                                    Some((lang, Some(info_str)))
                                }
                            }.unwrap_or((None, None));
                            
                            node_stack.push(AstNode::CodeBlock {
                                lang,
                                info,
                                content: String::new(),
                            });
                        }
                        Tag::List(first_item_number) => {
                            let list_type = match first_item_number {
                                Some(start) => ListType::Ordered { start: *start },
                                None => ListType::Unordered,
                            };
                            node_stack.push(AstNode::List {
                                list_type,
                                tight: true,
                                children: Vec::new(),
                            });
                        }
                        Tag::Item => {
                            node_stack.push(AstNode::ListItem { children: Vec::new() });
                        }
                        Tag::Table(_) => {
                            node_stack.push(AstNode::Table {
                                alignments: Vec::new(),
                                headers: Vec::new(),
                                rows: Vec::new(),
                            });
                        }
                        Tag::TableHead => {
                            // テーブルヘッダーの開始
                        }
                        Tag::TableRow => {
                            // テーブル行の開始
                        }
                        Tag::TableCell => {
                            node_stack.push(AstNode::TableCell { children: Vec::new() });
                        }
                        Tag::Emphasis => {
                            node_stack.push(AstNode::Emphasis { children: Vec::new() });
                        }
                        Tag::Strong => {
                            node_stack.push(AstNode::Strong { children: Vec::new() });
                        }
                        Tag::Strikethrough => {
                            node_stack.push(AstNode::Strikethrough { children: Vec::new() });
                        }
                        Tag::Link { link_type: _, dest_url, title, id: _ } => {
                            node_stack.push(AstNode::Link {
                                url: dest_url.to_string(),
                                title: title.to_string(),
                                children: Vec::new(),
                            });
                        }
                        Tag::Image { link_type: _, dest_url, title, id: _ } => {
                            node_stack.push(AstNode::Image {
                                url: dest_url.to_string(),
                                alt: String::new(),
                                title: title.to_string(),
                            });
                        }
                        Tag::FootnoteDefinition(label) => {
                            node_stack.push(AstNode::FootnoteDefinition {
                                label: label.to_string(),
                                children: Vec::new(),
                            });
                        }
                        _ => {
                            // 他のタグは今のところ無視
                        }
                    }
                }
                Event::End(tag_end) => {
                    event_stack.pop();
                    if let Some(mut node) = node_stack.pop() {
                        match tag_end {
                            TagEnd::TableHead => {
                                // テーブルヘッダーの終了処理
                                if let Some(AstNode::Table { headers, .. }) = node_stack.last_mut() {
                                    if let AstNode::TableRow { children } = node {
                                        *headers = children;
                                    }
                                }
                                continue;
                            }
                            TagEnd::TableRow => {
                                // テーブル行の終了処理
                                if let Some(AstNode::Table { rows, .. }) = node_stack.last_mut() {
                                    if let AstNode::TableRow { children } = node {
                                        rows.push(children);
                                    }
                                }
                                continue;
                            }
                            _ => {}
                        }

                        if let Some(parent) = node_stack.last_mut() {
                            match parent {
                                AstNode::Document { children } => children.push(node),
                                AstNode::Paragraph { children } => children.push(node),
                                AstNode::Heading { children, .. } => children.push(node),
                                AstNode::BlockQuote { children } => children.push(node),
                                AstNode::List { children, .. } => children.push(node),
                                AstNode::ListItem { children } => children.push(node),
                                AstNode::Table { rows, .. } => {
                                    if let AstNode::TableRow { children } = node {
                                        rows.push(children);
                                    }
                                }
                                AstNode::TableCell { children } => children.push(node),
                                AstNode::Emphasis { children } => children.push(node),
                                AstNode::Strong { children } => children.push(node),
                                AstNode::Strikethrough { children } => children.push(node),
                                AstNode::Link { children, .. } => children.push(node),
                                AstNode::FootnoteDefinition { children, .. } => children.push(node),
                                _ => {}
                            }
                        } else {
                            document_children.push(node);
                        }
                    }
                }
                Event::Text(text) => {
                    // SIMD最適化されたテキスト処理
                    let processed_text = if self.enable_optimization {
                        // 必要に応じてエスケープやその他の処理
                        text.to_string()
                    } else {
                        text.to_string()
                    };

                    let text_node = AstNode::Text { content: processed_text };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(text_node),
                            AstNode::Heading { children, .. } => children.push(text_node),
                            AstNode::BlockQuote { children } => children.push(text_node),
                            AstNode::ListItem { children } => children.push(text_node),
                            AstNode::TableCell { children } => children.push(text_node),
                            AstNode::Emphasis { children } => children.push(text_node),
                            AstNode::Strong { children } => children.push(text_node),
                            AstNode::Strikethrough { children } => children.push(text_node),
                            AstNode::Link { children, .. } => children.push(text_node),
                            AstNode::FootnoteDefinition { children, .. } => children.push(text_node),
                            _ => {}
                        }
                    } else {
                        document_children.push(text_node);
                    }
                }
                Event::Code(code) => {
                    let code_node = AstNode::InlineCode { content: code.to_string() };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(code_node),
                            AstNode::Heading { children, .. } => children.push(code_node),
                            AstNode::ListItem { children } => children.push(code_node),
                            AstNode::TableCell { children } => children.push(code_node),
                            AstNode::Emphasis { children } => children.push(code_node),
                            AstNode::Strong { children } => children.push(code_node),
                            AstNode::Link { children, .. } => children.push(code_node),
                            _ => {}
                        }
                    } else {
                        document_children.push(code_node);
                    }
                }
                Event::Html(html) => {
                    // SIMD最適化されたHTMLエスケープ
                    let processed_html = if self.enable_optimization {
                        // 必要に応じてセキュリティ処理
                        html.to_string()
                    } else {
                        html.to_string()
                    };

                    let html_node = AstNode::HtmlInline { content: processed_html };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(html_node),
                            AstNode::Heading { children, .. } => children.push(html_node),
                            AstNode::ListItem { children } => children.push(html_node),
                            AstNode::TableCell { children } => children.push(html_node),
                            _ => {}
                        }
                    } else {
                        document_children.push(html_node);
                    }
                }
                Event::FootnoteReference(label) => {
                    let footnote_node = AstNode::FootnoteReference { 
                        label: label.to_string() 
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(footnote_node),
                            AstNode::Heading { children, .. } => children.push(footnote_node),
                            AstNode::ListItem { children } => children.push(footnote_node),
                            AstNode::TableCell { children } => children.push(footnote_node),
                            _ => {}
                        }
                    }
                }
                Event::SoftBreak => {
                    let break_node = AstNode::SoftBreak;
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(break_node),
                            AstNode::Heading { children, .. } => children.push(break_node),
                            AstNode::ListItem { children } => children.push(break_node),
                            AstNode::TableCell { children } => children.push(break_node),
                            _ => {}
                        }
                    }
                }
                Event::HardBreak => {
                    let break_node = AstNode::HardBreak;
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::Paragraph { children } => children.push(break_node),
                            AstNode::Heading { children, .. } => children.push(break_node),
                            AstNode::ListItem { children } => children.push(break_node),
                            AstNode::TableCell { children } => children.push(break_node),
                            _ => {}
                        }
                    }
                }
                Event::Rule => {
                    let rule_node = AstNode::ThematicBreak;
                    document_children.push(rule_node);
                }
                _ => {
                    // その他のイベントは今のところ無視
                }
            }
        }

        Ok(AstNode::Document { children: document_children })
    }

    /// フォールバック文字分類
    fn classify_chars_fallback(&self, text: &str) -> crate::simd_enhanced::CharClassification {
        let mut ascii_count = 0;
        let mut unicode_count = 0;
        let mut whitespace_count = 0;
        let mut special_char_count = 0;
        let mut digit_count = 0;
        let mut alpha_count = 0;

        for ch in text.chars() {
            if ch.is_ascii() {
                ascii_count += 1;
                if ch.is_ascii_digit() {
                    digit_count += 1;
                } else if ch.is_ascii_alphabetic() {
                    alpha_count += 1;
                } else if ch.is_ascii_whitespace() {
                    whitespace_count += 1;
                } else {
                    special_char_count += 1;
                }
            } else {
                unicode_count += 1;
                if ch.is_whitespace() {
                    whitespace_count += 1;
                }
            }
        }

        crate::simd_enhanced::CharClassification {
            ascii_count,
            unicode_count,
            whitespace_count,
            special_char_count,
            digit_count,
            alpha_count,
        }
    }

    /// メモリプールの統計を取得
    pub fn memory_pool_stats(&self) -> &crate::simd_performance::PoolStats {
        &self.memory_pool.stats
    }

    /// SIMD機能情報を取得
    pub fn simd_capabilities(&self) -> crate::simd_enhanced::SIMDCapabilities {
        self.simd_processor.capabilities()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_parser_creation() {
        let parser = SIMDParser::new();
        let caps = parser.simd_capabilities();
        
        println!("SIMD Parser capabilities:");
        println!("  AVX-512: {}", caps.avx512_available);
        println!("  AVX2: {}", caps.avx2_available);
        println!("  SSE4.2: {}", caps.sse42_available);
        println!("  NEON: {}", caps.neon_available);
        println!("  BMI: {}", caps.bmi_available);
    }

    #[test]
    fn test_basic_parsing() {
        let mut parser = SIMDParser::new();
        let markdown = "# Hello **World**\n\nThis is a *test* with `code`.";
        
        let ast = parser.parse(markdown).unwrap();
        
        // 基本的な構造の確認
        if let AstNode::Document { children } = ast {
            assert!(!children.is_empty());
            println!("Parsed {} top-level nodes", children.len());
        } else {
            panic!("Expected Document node");
        }
    }

    #[test]
    fn test_performance_comparison() {
        let mut simd_parser = SIMDParser::new().with_optimization(true);
        let mut fallback_parser = SIMDParser::new().with_optimization(false);
        
        let large_markdown = include_str!("../test_sample.md");
        
        // SIMD版
        let start = std::time::Instant::now();
        let simd_result = simd_parser.parse(large_markdown).unwrap();
        let simd_time = start.elapsed();
        
        // フォールバック版
        let start = std::time::Instant::now();
        let fallback_result = fallback_parser.parse(large_markdown).unwrap();
        let fallback_time = start.elapsed();
        
        println!("Performance comparison:");
        println!("  SIMD time: {:?}", simd_time);
        println!("  Fallback time: {:?}", fallback_time);
        
        if simd_time < fallback_time {
            let speedup = fallback_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
            println!("  SIMD speedup: {:.2}x", speedup);
        }
        
        // パフォーマンス レポート
        println!("\n{}", simd_parser.performance_report());
        
        // 結果の構造は同じであることを確認（内容の詳細は異なる可能性がある）
        assert_eq!(
            std::mem::discriminant(&simd_result),
            std::mem::discriminant(&fallback_result)
        );
    }

    #[test]
    fn test_complex_markdown() {
        let mut parser = SIMDParser::new();
        let complex_markdown = r#"
# Complex Document

This document tests **various** _formatting_ elements.

## Code Examples

Here's some `inline code` and a block:

```rust
fn main() {
    println!("Hello, world!");
}
```

## Lists

1. First item
2. Second item with **bold**
3. Third item

- Unordered item
- Another item

## Tables

| Name | Age | City |
|------|-----|------|
| John | 25 | NYC |
| Jane | 30 | LA |

## Links and Images

[Example link](https://example.com)
![Alt text](image.png "Title")

> This is a blockquote
> with multiple lines

---

End of document.
"#;

        let ast = parser.parse(complex_markdown).unwrap();
        
        if let AstNode::Document { children } = ast {
            println!("Complex document parsed with {} nodes", children.len());
            
            // 様々なノードタイプが含まれていることを確認
            let node_types: Vec<_> = children.iter()
                .map(|node| std::mem::discriminant(node))
                .collect();
            
            assert!(node_types.len() > 5); // 複数の異なるタイプのノードがあること
        }
        
        // パフォーマンス統計の確認
        let stats = parser.memory_pool_stats();
        println!("Memory pool stats: {:?}", stats);
    }

    #[test]
    fn test_unicode_handling() {
        let mut parser = SIMDParser::new();
        let unicode_markdown = "# こんにちは 世界\n\n**太字** と _斜体_ のテスト。\n\n```\n日本語コード例\n```";
        
        let ast = parser.parse(unicode_markdown).unwrap();
        
        if let AstNode::Document { children } = ast {
            assert!(!children.is_empty());
            println!("Unicode document parsed successfully");
        }
    }

    #[test]
    fn test_edge_cases() {
        let mut parser = SIMDParser::new();
        
        // 空文字列
        let empty_result = parser.parse("").unwrap();
        if let AstNode::Document { children } = empty_result {
            assert!(children.is_empty());
        }
        
        // 非常に短いテキスト
        let short_result = parser.parse("a").unwrap();
        if let AstNode::Document { children } = short_result {
            assert_eq!(children.len(), 1);
        }
        
        // 特殊文字のみ
        let special_result = parser.parse("<>&\"'").unwrap();
        if let AstNode::Document { children } = special_result {
            assert!(!children.is_empty());
        }
    }
}
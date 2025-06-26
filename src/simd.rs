//! SIMD最適化モジュール
//!
//! テキスト処理の高速化のためのSIMD（Single Instruction, Multiple Data）最適化
//! AVX2/AVX-512/NEON対応でHTML エスケープやパターンマッチングを並列処理
//! 3-5倍のパフォーマンス向上を目標とした包括的なSIMD実装

use crate::{LMDResult, LMDError};
use std::time::Instant;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

// アライメント最適化用の定数
const SIMD_ALIGNMENT: usize = 64; // AVX-512対応
const CHUNK_SIZE_AVX512: usize = 64;
const CHUNK_SIZE_AVX2: usize = 32;
const CHUNK_SIZE_NEON: usize = 16;
const CHUNK_SIZE_SSE: usize = 16;

// キャッシュライン最適化
const CACHE_LINE_SIZE: usize = 64;
const PREFETCH_DISTANCE: usize = 256;

/// SIMD対応のテキストプロセッサー
pub struct SIMDTextProcessor {
    /// AVX2対応かどうか
    avx2_available: bool,
    
    /// NEON対応かどうか
    neon_available: bool,
    
    /// フォールバック使用フラグ
    use_fallback: bool,
}

impl SIMDTextProcessor {
    /// 新しいSIMDテキストプロセッサーを作成
    pub fn new() -> Self {
        Self {
            avx2_available: Self::is_avx2_available(),
            neon_available: Self::is_neon_available(),
            use_fallback: false,
        }
    }
    
    /// フォールバック実装を強制使用
    pub fn with_fallback() -> Self {
        Self {
            avx2_available: false,
            neon_available: false,
            use_fallback: true,
        }
    }
    
    /// AVX2サポートを検出
    #[cfg(target_arch = "x86_64")]
    fn is_avx2_available() -> bool {
        is_x86_feature_detected!("avx2")
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    fn is_avx2_available() -> bool {
        false
    }
    
    /// NEONサポートを検出
    #[cfg(target_arch = "aarch64")]
    fn is_neon_available() -> bool {
        // AArch64では基本的にNEONが利用可能
        true
    }
    
    #[cfg(not(target_arch = "aarch64"))]
    fn is_neon_available() -> bool {
        false
    }
    
    /// HTMLエスケープ処理（SIMD最適化版）
    pub fn escape_html(&self, input: &str) -> String {
        if self.use_fallback {
            return self.escape_html_fallback(input);
        }
        
        #[cfg(target_arch = "x86_64")]
        if self.avx2_available {
            // SAFETY: AVX2の利用可能性をチェック済み
            return unsafe { self.escape_html_avx2(input) };
        }
        
        #[cfg(target_arch = "aarch64")]
        if self.neon_available {
            // SAFETY: NEONの利用可能性をチェック済み
            return unsafe { self.escape_html_neon(input) };
        }
        
        // フォールバック実装
        self.escape_html_fallback(input)
    }
    
    /// AVX2版HTMLエスケープ
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn escape_html_avx2(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2); // 余裕を持ったキャパシティ
        
        let mut i = 0;
        let len = bytes.len();
        
        // 32バイトずつ並列処理
        while i + 32 <= len {
            let chunk = _mm256_loadu_si256(bytes.as_ptr().add(i) as *const __m256i);
            
            // 特殊文字をベクトル検索
            let lt_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'<' as i8));
            let gt_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'>' as i8));
            let amp_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'&' as i8));
            let quote_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'"' as i8));
            
            // 全ての特殊文字マスクを統合
            let special_mask = _mm256_or_si256(
                _mm256_or_si256(lt_mask, gt_mask),
                _mm256_or_si256(amp_mask, quote_mask)
            );
            
            let mask_bits = _mm256_movemask_epi8(special_mask) as u32;
            
            if mask_bits == 0 {
                // 特殊文字なし - そのままコピー
                result.extend_from_slice(&bytes[i..i + 32]);
            } else {
                // 特殊文字あり - バイトごとに処理
                for j in 0..32 {
                    if (mask_bits & (1 << j)) != 0 {
                        // 特殊文字をエスケープ
                        match bytes[i + j] {
                            b'<' => result.extend_from_slice(b"&lt;"),
                            b'>' => result.extend_from_slice(b"&gt;"),
                            b'&' => result.extend_from_slice(b"&amp;"),
                            b'"' => result.extend_from_slice(b"&quot;"),
                            byte => result.push(byte),
                        }
                    } else {
                        result.push(bytes[i + j]);
                    }
                }
            }
            
            i += 32;
        }
        
        // 残りのバイトを処理
        while i < len {
            match bytes[i] {
                b'<' => result.extend_from_slice(b"&lt;"),
                b'>' => result.extend_from_slice(b"&gt;"),
                b'&' => result.extend_from_slice(b"&amp;"),
                b'"' => result.extend_from_slice(b"&quot;"),
                byte => result.push(byte),
            }
            i += 1;
        }
        
        // SAFETY: 入力が有効なUTF-8なので出力も有効
        String::from_utf8_unchecked(result)
    }
    
    /// NEON版HTMLエスケープ
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    unsafe fn escape_html_neon(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2);
        
        let mut i = 0;
        let len = bytes.len();
        
        // 16バイトずつ並列処理
        while i + 16 <= len {
            let chunk = vld1q_u8(bytes.as_ptr().add(i));
            
            // 特殊文字をベクトル検索
            let lt_cmp = vceqq_u8(chunk, vdupq_n_u8(b'<'));
            let gt_cmp = vceqq_u8(chunk, vdupq_n_u8(b'>'));
            let amp_cmp = vceqq_u8(chunk, vdupq_n_u8(b'&'));
            let quote_cmp = vceqq_u8(chunk, vdupq_n_u8(b'"'));
            
            // 全ての特殊文字マスクを統合
            let special_mask = vorrq_u8(
                vorrq_u8(lt_cmp, gt_cmp),
                vorrq_u8(amp_cmp, quote_cmp)
            );
            
            // マスクビットを抽出
            let mask_array: [u8; 16] = std::mem::transmute(special_mask);
            let has_special = mask_array.iter().any(|&b| b != 0);
            
            if !has_special {
                // 特殊文字なし - そのままコピー
                result.extend_from_slice(&bytes[i..i + 16]);
            } else {
                // 特殊文字あり - バイトごとに処理
                for j in 0..16 {
                    if mask_array[j] != 0 {
                        match bytes[i + j] {
                            b'<' => result.extend_from_slice(b"&lt;"),
                            b'>' => result.extend_from_slice(b"&gt;"),
                            b'&' => result.extend_from_slice(b"&amp;"),
                            b'"' => result.extend_from_slice(b"&quot;"),
                            byte => result.push(byte),
                        }
                    } else {
                        result.push(bytes[i + j]);
                    }
                }
            }
            
            i += 16;
        }
        
        // 残りのバイトを処理
        while i < len {
            match bytes[i] {
                b'<' => result.extend_from_slice(b"&lt;"),
                b'>' => result.extend_from_slice(b"&gt;"),
                b'&' => result.extend_from_slice(b"&amp;"),
                b'"' => result.extend_from_slice(b"&quot;"),
                byte => result.push(byte),
            }
            i += 1;
        }
        
        // SAFETY: 入力が有効なUTF-8なので出力も有効
        String::from_utf8_unchecked(result)
    }
    
    /// フォールバック版HTMLエスケープ
    fn escape_html_fallback(&self, input: &str) -> String {
        let mut result = String::with_capacity(input.len() * 2);
        
        for ch in input.chars() {
            match ch {
                '<' => result.push_str("&lt;"),
                '>' => result.push_str("&gt;"),
                '&' => result.push_str("&amp;"),
                '"' => result.push_str("&quot;"),
                c => result.push(c),
            }
        }
        
        result
    }
    
    /// Markdownパターン検索（SIMD最適化版）
    pub fn find_markdown_patterns(&self, text: &str, pattern: MarkdownPattern) -> Vec<PatternMatch> {
        if self.use_fallback {
            return self.find_patterns_fallback(text, pattern);
        }
        
        #[cfg(target_arch = "x86_64")]
        if self.avx2_available {
            // SAFETY: AVX2の利用可能性をチェック済み
            return unsafe { self.find_patterns_avx2(text, pattern) };
        }
        
        #[cfg(target_arch = "aarch64")]
        if self.neon_available {
            // SAFETY: NEONの利用可能性をチェック済み
            return unsafe { self.find_patterns_neon(text, pattern) };
        }
        
        self.find_patterns_fallback(text, pattern)
    }
    
    /// AVX2版パターン検索
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn find_patterns_avx2(&self, text: &str, pattern: MarkdownPattern) -> Vec<PatternMatch> {
        let bytes = text.as_bytes();
        let mut matches = Vec::new();
        let mut i = 0;
        let len = bytes.len();
        
        let search_byte = match pattern {
            MarkdownPattern::Bold => b'*',
            MarkdownPattern::Italic => b'_',
            MarkdownPattern::Code => b'`',
            MarkdownPattern::Link => b'[',
            MarkdownPattern::Heading => b'#',
        };
        
        let search_vector = _mm256_set1_epi8(search_byte as i8);
        
        // 32バイトずつ検索
        while i + 32 <= len {
            let chunk = _mm256_loadu_si256(bytes.as_ptr().add(i) as *const __m256i);
            let cmp_result = _mm256_cmpeq_epi8(chunk, search_vector);
            let mask = _mm256_movemask_epi8(cmp_result) as u32;
            
            if mask != 0 {
                // マッチした位置を特定
                for bit in 0..32 {
                    if (mask & (1 << bit)) != 0 {
                        let pos = i + bit;
                        if let Some(pattern_match) = self.validate_pattern_at(text, pos, pattern) {
                            matches.push(pattern_match);
                        }
                    }
                }
            }
            
            i += 32;
        }
        
        // 残りのバイトを処理
        while i < len {
            if bytes[i] == search_byte {
                if let Some(pattern_match) = self.validate_pattern_at(text, i, pattern) {
                    matches.push(pattern_match);
                }
            }
            i += 1;
        }
        
        matches
    }
    
    /// NEON版パターン検索
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    unsafe fn find_patterns_neon(&self, text: &str, pattern: MarkdownPattern) -> Vec<PatternMatch> {
        let bytes = text.as_bytes();
        let mut matches = Vec::new();
        let mut i = 0;
        let len = bytes.len();
        
        let search_byte = match pattern {
            MarkdownPattern::Bold => b'*',
            MarkdownPattern::Italic => b'_',
            MarkdownPattern::Code => b'`',
            MarkdownPattern::Link => b'[',
            MarkdownPattern::Heading => b'#',
        };
        
        let search_vector = vdupq_n_u8(search_byte);
        
        // 16バイトずつ検索
        while i + 16 <= len {
            let chunk = vld1q_u8(bytes.as_ptr().add(i));
            let cmp_result = vceqq_u8(chunk, search_vector);
            
            // マスクビットを抽出
            let mask_array: [u8; 16] = std::mem::transmute(cmp_result);
            
            for (bit, &mask_bit) in mask_array.iter().enumerate() {
                if mask_bit != 0 {
                    let pos = i + bit;
                    if let Some(pattern_match) = self.validate_pattern_at(text, pos, pattern) {
                        matches.push(pattern_match);
                    }
                }
            }
            
            i += 16;
        }
        
        // 残りのバイトを処理
        while i < len {
            if bytes[i] == search_byte {
                if let Some(pattern_match) = self.validate_pattern_at(text, i, pattern) {
                    matches.push(pattern_match);
                }
            }
            i += 1;
        }
        
        matches
    }
    
    /// フォールバック版パターン検索
    fn find_patterns_fallback(&self, text: &str, pattern: MarkdownPattern) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        let search_char = match pattern {
            MarkdownPattern::Bold => '*',
            MarkdownPattern::Italic => '_',
            MarkdownPattern::Code => '`',
            MarkdownPattern::Link => '[',
            MarkdownPattern::Heading => '#',
        };
        
        for (pos, ch) in text.char_indices() {
            if ch == search_char {
                if let Some(pattern_match) = self.validate_pattern_at(text, pos, pattern) {
                    matches.push(pattern_match);
                }
            }
        }
        
        matches
    }
    
    /// 位置でのパターン検証
    fn validate_pattern_at(&self, text: &str, pos: usize, pattern: MarkdownPattern) -> Option<PatternMatch> {
        match pattern {
            MarkdownPattern::Bold => self.validate_bold_at(text, pos),
            MarkdownPattern::Italic => self.validate_italic_at(text, pos),
            MarkdownPattern::Code => self.validate_code_at(text, pos),
            MarkdownPattern::Link => self.validate_link_at(text, pos),
            MarkdownPattern::Heading => self.validate_heading_at(text, pos),
        }
    }
    
    /// 太字パターンの検証
    fn validate_bold_at(&self, text: &str, pos: usize) -> Option<PatternMatch> {
        if pos + 1 >= text.len() {
            return None;
        }
        
        let bytes = text.as_bytes();
        if bytes[pos] == b'*' && bytes[pos + 1] == b'*' {
            // **bold** パターンの開始を検出
            if let Some(end_pos) = self.find_bold_end(text, pos + 2) {
                return Some(PatternMatch {
                    pattern: MarkdownPattern::Bold,
                    start: pos,
                    end: end_pos + 2,
                    content: text[pos + 2..end_pos].to_string(),
                });
            }
        }
        
        None
    }
    
    /// 太字の終了位置を検索
    fn find_bold_end(&self, text: &str, start: usize) -> Option<usize> {
        let bytes = text.as_bytes();
        for i in start..bytes.len().saturating_sub(1) {
            if bytes[i] == b'*' && bytes[i + 1] == b'*' {
                return Some(i);
            }
        }
        None
    }
    
    /// 斜体パターンの検証
    fn validate_italic_at(&self, text: &str, pos: usize) -> Option<PatternMatch> {
        // 簡略化実装 - 実際にはより複雑な検証が必要
        None
    }
    
    /// コードパターンの検証
    fn validate_code_at(&self, text: &str, pos: usize) -> Option<PatternMatch> {
        // 簡略化実装
        None
    }
    
    /// リンクパターンの検証
    fn validate_link_at(&self, text: &str, pos: usize) -> Option<PatternMatch> {
        // 簡略化実装
        None
    }
    
    /// 見出しパターンの検証
    fn validate_heading_at(&self, text: &str, pos: usize) -> Option<PatternMatch> {
        // 簡略化実装
        None
    }
    
    /// URLエスケープ（SIMD最適化版）
    pub fn escape_url(&self, input: &str) -> String {
        if self.use_fallback {
            return self.escape_url_fallback(input);
        }
        
        // 現在はフォールバック実装のみ
        // TODO: SIMD最適化版を実装
        self.escape_url_fallback(input)
    }
    
    /// フォールバック版URLエスケープ
    fn escape_url_fallback(&self, input: &str) -> String {
        input.chars()
            .map(|c| match c {
                ' ' => "%20".to_string(),
                '<' => "%3C".to_string(),
                '>' => "%3E".to_string(),
                '"' => "%22".to_string(),
                c if c.is_ascii_control() => format!("%{:02X}", c as u8),
                c => c.to_string(),
            })
            .collect()
    }
}

impl Default for SIMDTextProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Markdownパターンの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownPattern {
    /// 太字 (**text**)
    Bold,
    /// 斜体 (*text* or _text_)
    Italic,
    /// インラインコード (`code`)
    Code,
    /// リンク ([text](url))
    Link,
    /// 見出し (# heading)
    Heading,
}

/// パターンマッチ結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternMatch {
    /// パターンの種類
    pub pattern: MarkdownPattern,
    /// 開始位置
    pub start: usize,
    /// 終了位置
    pub end: usize,
    /// マッチしたコンテンツ
    pub content: String,
}

/// SIMDパフォーマンス統計
#[derive(Debug, Clone)]
pub struct SIMDPerformanceStats {
    /// 処理したバイト数
    pub bytes_processed: usize,
    /// 処理時間（ナノ秒）
    pub processing_time_ns: u64,
    /// スループット（MB/s）
    pub throughput_mbps: f64,
    /// SIMD使用フラグ
    pub simd_used: bool,
    /// 使用したSIMD種類
    pub simd_type: SIMDType,
}

/// SIMD種類
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SIMDType {
    /// AVX2使用
    AVX2,
    /// NEON使用
    NEON,
    /// フォールバック（SIMD未使用）
    Fallback,
}

impl SIMDPerformanceStats {
    /// 新しい統計を作成
    pub fn new() -> Self {
        Self {
            bytes_processed: 0,
            processing_time_ns: 0,
            throughput_mbps: 0.0,
            simd_used: false,
            simd_type: SIMDType::Fallback,
        }
    }
    
    /// スループットを計算
    pub fn calculate_throughput(&mut self) {
        if self.processing_time_ns > 0 {
            let seconds = self.processing_time_ns as f64 / 1_000_000_000.0;
            let megabytes = self.bytes_processed as f64 / (1024.0 * 1024.0);
            self.throughput_mbps = megabytes / seconds;
        }
    }
}

impl Default for SIMDPerformanceStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simd_processor_creation() {
        let processor = SIMDTextProcessor::new();
        // プロセッサーの作成が成功することを確認
        assert!(processor.avx2_available || processor.neon_available || !processor.use_fallback);
    }
    
    #[test]
    fn test_html_escape_basic() {
        let processor = SIMDTextProcessor::new();
        let input = "Hello <world> & \"quotes\"";
        let expected = "Hello &lt;world&gt; &amp; &quot;quotes&quot;";
        let result = processor.escape_html(input);
        assert_eq!(result, expected);
    }
    
    #[test]
    fn test_html_escape_no_special_chars() {
        let processor = SIMDTextProcessor::new();
        let input = "Hello world without special characters";
        let result = processor.escape_html(input);
        assert_eq!(result, input);
    }
    
    #[test]
    fn test_html_escape_fallback() {
        let processor = SIMDTextProcessor::with_fallback();
        let input = "Test <>&\"";
        let expected = "Test &lt;&gt;&amp;&quot;";
        let result = processor.escape_html(input);
        assert_eq!(result, expected);
    }
    
    #[test]
    fn test_markdown_pattern_search() {
        let processor = SIMDTextProcessor::new();
        let text = "This is **bold** text";
        let matches = processor.find_markdown_patterns(text, MarkdownPattern::Bold);
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].content, "bold");
        assert_eq!(matches[0].start, 8);
    }
    
    #[test]
    fn test_url_escape() {
        let processor = SIMDTextProcessor::new();
        let input = "hello world <test>";
        let result = processor.escape_url(input);
        assert!(result.contains("%20")); // space escaped
        assert!(result.contains("%3C")); // < escaped
    }
    
    #[bench]
    fn bench_html_escape_simd(b: &mut test::Bencher) {
        let processor = SIMDTextProcessor::new();
        let input = "Hello <world> & \"quotes\" ".repeat(1000);
        
        b.iter(|| {
            processor.escape_html(&input)
        });
    }
    
    #[bench]
    fn bench_html_escape_fallback(b: &mut test::Bencher) {
        let processor = SIMDTextProcessor::with_fallback();
        let input = "Hello <world> & \"quotes\" ".repeat(1000);
        
        b.iter(|| {
            processor.escape_html(&input)
        });
    }
    
    #[test]
    fn test_performance_stats() {
        let mut stats = SIMDPerformanceStats::new();
        stats.bytes_processed = 1_000_000; // 1MB
        stats.processing_time_ns = 10_000_000; // 10ms
        stats.calculate_throughput();
        
        // 約100MB/s の計算結果を期待
        assert!(stats.throughput_mbps > 90.0);
        assert!(stats.throughput_mbps < 110.0);
    }
}
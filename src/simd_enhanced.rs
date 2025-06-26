//! 拡張SIMD最適化モジュール
//!
//! LightningMDの3-5倍パフォーマンス向上を目標とした包括的SIMD実装
//! AVX-512/AVX2/SSE4.2/NEON対応での高速テキスト処理

use crate::{LMDResult, LMDError};
use std::time::Instant;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

// SIMD最適化定数
const SIMD_ALIGNMENT: usize = 64;
const CHUNK_SIZE_AVX512: usize = 64;
const CHUNK_SIZE_AVX2: usize = 32;
const CHUNK_SIZE_SSE: usize = 16;
const CHUNK_SIZE_NEON: usize = 16;
const PREFETCH_DISTANCE: usize = 256;

/// 拡張SIMDテキストプロセッサー
pub struct EnhancedSIMDProcessor {
    capabilities: SIMDCapabilities,
    selected_simd: SIMDType,
    stats: SIMDPerformanceStats,
}

/// SIMD機能検出結果
#[derive(Debug, Clone, Copy)]
pub struct SIMDCapabilities {
    pub avx512_available: bool,
    pub avx2_available: bool,
    pub sse42_available: bool,
    pub neon_available: bool,
    pub bmi_available: bool,
}

/// SIMD種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SIMDType {
    AVX512,
    AVX2,
    SSE42,
    NEON,
    Fallback,
}

/// SIMD操作統計
#[derive(Debug, Clone)]
pub struct SIMDOperationStats {
    pub bytes_processed: usize,
    pub processing_time_ns: u64,
    pub simd_type: SIMDType,
}

/// SIMD性能統計
#[derive(Debug, Clone)]
pub struct SIMDPerformanceStats {
    pub total_operations: usize,
    pub total_bytes_processed: usize,
    pub total_processing_time_ns: u64,
    pub average_throughput_mbps: f64,
    pub simd_type: SIMDType,
}

impl EnhancedSIMDProcessor {
    /// 新しい拡張SIMDプロセッサーを作成
    pub fn new() -> Self {
        let capabilities = Self::detect_simd_capabilities();
        let selected_simd = Self::select_best_simd(&capabilities);
        
        Self {
            capabilities,
            selected_simd,
            stats: SIMDPerformanceStats::new(),
        }
    }
    
    /// フォールバック実装を強制使用
    pub fn with_fallback() -> Self {
        Self {
            capabilities: SIMDCapabilities {
                avx512_available: false,
                avx2_available: false,
                sse42_available: false,
                neon_available: false,
                bmi_available: false,
            },
            selected_simd: SIMDType::Fallback,
            stats: SIMDPerformanceStats::new(),
        }
    }
    
    /// SIMD機能を包括的に検出
    fn detect_simd_capabilities() -> SIMDCapabilities {
        SIMDCapabilities {
            avx512_available: Self::is_avx512_available(),
            avx2_available: Self::is_avx2_available(),
            sse42_available: Self::is_sse42_available(),
            neon_available: Self::is_neon_available(),
            bmi_available: Self::is_bmi_available(),
        }
    }
    
    /// 最適なSIMD実装を選択
    fn select_best_simd(caps: &SIMDCapabilities) -> SIMDType {
        if caps.avx512_available {
            SIMDType::AVX512
        } else if caps.avx2_available {
            SIMDType::AVX2
        } else if caps.sse42_available {
            SIMDType::SSE42
        } else if caps.neon_available {
            SIMDType::NEON
        } else {
            SIMDType::Fallback
        }
    }
    
    /// AVX-512サポートを検出
    #[cfg(target_arch = "x86_64")]
    fn is_avx512_available() -> bool {
        is_x86_feature_detected!("avx512f") && 
        is_x86_feature_detected!("avx512bw") &&
        is_x86_feature_detected!("avx512vl")
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    fn is_avx512_available() -> bool {
        false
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
    
    /// SSE4.2サポートを検出
    #[cfg(target_arch = "x86_64")]
    fn is_sse42_available() -> bool {
        is_x86_feature_detected!("sse4.2")
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    fn is_sse42_available() -> bool {
        false
    }
    
    /// NEONサポートを検出
    #[cfg(target_arch = "aarch64")]
    fn is_neon_available() -> bool {
        std::arch::is_aarch64_feature_detected!("neon")
    }
    
    #[cfg(not(target_arch = "aarch64"))]
    fn is_neon_available() -> bool {
        false
    }
    
    /// BMI（Bit Manipulation Instructions）サポートを検出
    #[cfg(target_arch = "x86_64")]
    fn is_bmi_available() -> bool {
        is_x86_feature_detected!("bmi1") && is_x86_feature_detected!("bmi2")
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    fn is_bmi_available() -> bool {
        false
    }
    
    /// HTMLエスケープ処理（高性能版）
    pub fn escape_html_fast(&self, input: &str) -> String {
        let (result, stats) = self.escape_html_with_stats(input);
        self.update_stats(stats);
        result
    }
    
    /// HTMLエスケープ処理（統計付き）
    pub fn escape_html_with_stats(&self, input: &str) -> (String, SIMDOperationStats) {
        let start_time = Instant::now();
        let bytes_processed = input.len();
        
        let result = match self.selected_simd {
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX512 => unsafe { self.escape_html_avx512(input) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX2 => unsafe { self.escape_html_avx2(input) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::SSE42 => unsafe { self.escape_html_sse42(input) },
            #[cfg(target_arch = "aarch64")]
            SIMDType::NEON => unsafe { self.escape_html_neon(input) },
            _ => self.escape_html_fallback(input),
        };
        
        let processing_time = start_time.elapsed();
        let stats = SIMDOperationStats {
            bytes_processed,
            processing_time_ns: processing_time.as_nanos() as u64,
            simd_type: self.selected_simd,
        };
        
        (result, stats)
    }
    
    /// 高速文字列検索（複数パターン対応）
    pub fn multi_pattern_search(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        match self.selected_simd {
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX512 => unsafe { self.multi_search_avx512(text, patterns) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX2 => unsafe { self.multi_search_avx2(text, patterns) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::SSE42 => unsafe { self.multi_search_sse42(text, patterns) },
            #[cfg(target_arch = "aarch64")]
            SIMDType::NEON => unsafe { self.multi_search_neon(text, patterns) },
            _ => self.multi_search_fallback(text, patterns),
        }
    }
    
    /// Unicode文字分類の高速化
    pub fn classify_chars_fast(&self, text: &str) -> CharClassification {
        match self.selected_simd {
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX512 => unsafe { self.classify_chars_avx512(text) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX2 => unsafe { self.classify_chars_avx2(text) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::SSE42 => unsafe { self.classify_chars_sse42(text) },
            #[cfg(target_arch = "aarch64")]
            SIMDType::NEON => unsafe { self.classify_chars_neon(text) },
            _ => self.classify_chars_fallback(text),
        }
    }
    
    /// 行末検出と正規化
    pub fn normalize_line_endings(&self, text: &str) -> String {
        match self.selected_simd {
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX512 => unsafe { self.normalize_endings_avx512(text) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::AVX2 => unsafe { self.normalize_endings_avx2(text) },
            #[cfg(target_arch = "x86_64")]
            SIMDType::SSE42 => unsafe { self.normalize_endings_sse42(text) },
            #[cfg(target_arch = "aarch64")]
            SIMDType::NEON => unsafe { self.normalize_endings_neon(text) },
            _ => self.normalize_endings_fallback(text),
        }
    }
    
    /// 統計を更新
    fn update_stats(&mut self, operation_stats: SIMDOperationStats) {
        self.stats.add_operation(operation_stats);
    }
    
    /// 現在の統計を取得
    pub fn stats(&self) -> &SIMDPerformanceStats {
        &self.stats
    }
    
    /// 機能情報を取得
    pub fn capabilities(&self) -> SIMDCapabilities {
        self.capabilities
    }
    
    /// 選択されたSIMD種類を取得
    pub fn selected_simd(&self) -> SIMDType {
        self.selected_simd
    }
}

/// パターンマッチ結果
#[derive(Debug, Clone)]
pub struct PatternMatch {
    pub pattern: String,
    pub start: usize,
    pub end: usize,
    pub content: String,
}

/// 文字分類結果
#[derive(Debug, Clone)]
pub struct CharClassification {
    pub ascii_count: usize,
    pub unicode_count: usize,
    pub whitespace_count: usize,
    pub special_char_count: usize,
    pub digit_count: usize,
    pub alpha_count: usize,
}

// AVX-512実装
#[cfg(target_arch = "x86_64")]
impl EnhancedSIMDProcessor {
    #[target_feature(enable = "avx512f,avx512bw,avx512vl")]
    unsafe fn escape_html_avx512(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2);
        
        let mut i = 0;
        let len = bytes.len();
        
        while i + CHUNK_SIZE_AVX512 <= len {
            // プリフェッチでキャッシュ効率を向上
            if i + PREFETCH_DISTANCE < len {
                _mm_prefetch(
                    bytes.as_ptr().add(i + PREFETCH_DISTANCE) as *const i8,
                    _MM_HINT_T0
                );
            }
            
            let chunk = _mm512_loadu_si512(bytes.as_ptr().add(i) as *const __m512i);
            
            // 特殊文字をベクトル検索
            let lt_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'<' as i8));
            let gt_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'>' as i8));
            let amp_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'&' as i8));
            let quote_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'"' as i8));
            let apos_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\'' as i8));
            
            let special_mask = lt_mask | gt_mask | amp_mask | quote_mask | apos_mask;
            
            if special_mask == 0 {
                result.extend_from_slice(&bytes[i..i + CHUNK_SIZE_AVX512]);
            } else {
                self.process_special_chars_avx512(&bytes[i..i + CHUNK_SIZE_AVX512], special_mask, &mut result);
            }
            
            i += CHUNK_SIZE_AVX512;
        }
        
        self.process_remaining_bytes(&bytes[i..], &mut result);
        String::from_utf8_unchecked(result)
    }
    
    fn process_special_chars_avx512(&self, chunk: &[u8], mask: u64, result: &mut Vec<u8>) {
        for (j, &byte) in chunk.iter().enumerate() {
            if (mask & (1u64 << j)) != 0 {
                match byte {
                    b'<' => result.extend_from_slice(b"&lt;"),
                    b'>' => result.extend_from_slice(b"&gt;"),
                    b'&' => result.extend_from_slice(b"&amp;"),
                    b'"' => result.extend_from_slice(b"&quot;"),
                    b'\'' => result.extend_from_slice(b"&#39;"),
                    _ => result.push(byte),
                }
            } else {
                result.push(byte);
            }
        }
    }
    
    #[target_feature(enable = "avx2")]
    unsafe fn escape_html_avx2(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2);
        
        let mut i = 0;
        let len = bytes.len();
        
        while i + CHUNK_SIZE_AVX2 <= len {
            if i + PREFETCH_DISTANCE < len {
                _mm_prefetch(
                    bytes.as_ptr().add(i + PREFETCH_DISTANCE) as *const i8,
                    _MM_HINT_T0
                );
            }
            
            let chunk = _mm256_loadu_si256(bytes.as_ptr().add(i) as *const __m256i);
            
            let lt_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'<' as i8));
            let gt_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'>' as i8));
            let amp_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'&' as i8));
            let quote_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'"' as i8));
            let apos_mask = _mm256_cmpeq_epi8(chunk, _mm256_set1_epi8(b'\'' as i8));
            
            let special_mask = _mm256_or_si256(
                _mm256_or_si256(
                    _mm256_or_si256(lt_mask, gt_mask),
                    _mm256_or_si256(amp_mask, quote_mask)
                ),
                apos_mask
            );
            
            let mask_bits = _mm256_movemask_epi8(special_mask) as u32;
            
            if mask_bits == 0 {
                result.extend_from_slice(&bytes[i..i + CHUNK_SIZE_AVX2]);
            } else {
                self.process_special_chars_avx2(&bytes[i..i + CHUNK_SIZE_AVX2], mask_bits, &mut result);
            }
            
            i += CHUNK_SIZE_AVX2;
        }
        
        self.process_remaining_bytes(&bytes[i..], &mut result);
        String::from_utf8_unchecked(result)
    }
    
    fn process_special_chars_avx2(&self, chunk: &[u8], mask: u32, result: &mut Vec<u8>) {
        for (j, &byte) in chunk.iter().enumerate() {
            if (mask & (1u32 << j)) != 0 {
                match byte {
                    b'<' => result.extend_from_slice(b"&lt;"),
                    b'>' => result.extend_from_slice(b"&gt;"),
                    b'&' => result.extend_from_slice(b"&amp;"),
                    b'"' => result.extend_from_slice(b"&quot;"),
                    b'\'' => result.extend_from_slice(b"&#39;"),
                    _ => result.push(byte),
                }
            } else {
                result.push(byte);
            }
        }
    }
    
    #[target_feature(enable = "sse4.2")]
    unsafe fn escape_html_sse42(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2);
        
        let mut i = 0;
        let len = bytes.len();
        
        while i + CHUNK_SIZE_SSE <= len {
            let chunk = _mm_loadu_si128(bytes.as_ptr().add(i) as *const __m128i);
            
            let lt_mask = _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'<' as i8));
            let gt_mask = _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'>' as i8));
            let amp_mask = _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'&' as i8));
            let quote_mask = _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'"' as i8));
            let apos_mask = _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'\'' as i8));
            
            let special_mask = _mm_or_si128(
                _mm_or_si128(
                    _mm_or_si128(lt_mask, gt_mask),
                    _mm_or_si128(amp_mask, quote_mask)
                ),
                apos_mask
            );
            
            let mask_bits = _mm_movemask_epi8(special_mask) as u16;
            
            if mask_bits == 0 {
                result.extend_from_slice(&bytes[i..i + CHUNK_SIZE_SSE]);
            } else {
                self.process_special_chars_sse(&bytes[i..i + CHUNK_SIZE_SSE], mask_bits, &mut result);
            }
            
            i += CHUNK_SIZE_SSE;
        }
        
        self.process_remaining_bytes(&bytes[i..], &mut result);
        String::from_utf8_unchecked(result)
    }
    
    fn process_special_chars_sse(&self, chunk: &[u8], mask: u16, result: &mut Vec<u8>) {
        for (j, &byte) in chunk.iter().enumerate() {
            if (mask & (1u16 << j)) != 0 {
                match byte {
                    b'<' => result.extend_from_slice(b"&lt;"),
                    b'>' => result.extend_from_slice(b"&gt;"),
                    b'&' => result.extend_from_slice(b"&amp;"),
                    b'"' => result.extend_from_slice(b"&quot;"),
                    b'\'' => result.extend_from_slice(b"&#39;"),
                    _ => result.push(byte),
                }
            } else {
                result.push(byte);
            }
        }
    }
    
    // 高速パターン検索実装
    #[target_feature(enable = "avx512f,avx512bw")]
    unsafe fn multi_search_avx512(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        let bytes = text.as_bytes();
        
        // 最初の文字による高速フィルタリング
        for pattern in patterns {
            if pattern.is_empty() { continue; }
            let first_byte = pattern.as_bytes()[0];
            let search_vector = _mm512_set1_epi8(first_byte as i8);
            
            let mut i = 0;
            while i + CHUNK_SIZE_AVX512 <= bytes.len() {
                let chunk = _mm512_loadu_si512(bytes.as_ptr().add(i) as *const __m512i);
                let cmp_result = _mm512_cmpeq_epi8_mask(chunk, search_vector);
                
                if cmp_result != 0 {
                    // 候補位置での詳細マッチング
                    for bit in 0..64 {
                        if (cmp_result & (1u64 << bit)) != 0 {
                            let pos = i + bit;
                            if self.matches_pattern_at(text, pos, pattern) {
                                matches.push(PatternMatch {
                                    pattern: pattern.to_string(),
                                    start: pos,
                                    end: pos + pattern.len(),
                                    content: pattern.to_string(),
                                });
                            }
                        }
                    }
                }
                i += CHUNK_SIZE_AVX512;
            }
        }
        
        matches
    }
    
    #[target_feature(enable = "avx2")]
    unsafe fn multi_search_avx2(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        let bytes = text.as_bytes();
        
        for pattern in patterns {
            if pattern.is_empty() { continue; }
            let first_byte = pattern.as_bytes()[0];
            let search_vector = _mm256_set1_epi8(first_byte as i8);
            
            let mut i = 0;
            while i + CHUNK_SIZE_AVX2 <= bytes.len() {
                let chunk = _mm256_loadu_si256(bytes.as_ptr().add(i) as *const __m256i);
                let cmp_result = _mm256_cmpeq_epi8(chunk, search_vector);
                let mask = _mm256_movemask_epi8(cmp_result) as u32;
                
                if mask != 0 {
                    for bit in 0..32 {
                        if (mask & (1u32 << bit)) != 0 {
                            let pos = i + bit;
                            if self.matches_pattern_at(text, pos, pattern) {
                                matches.push(PatternMatch {
                                    pattern: pattern.to_string(),
                                    start: pos,
                                    end: pos + pattern.len(),
                                    content: pattern.to_string(),
                                });
                            }
                        }
                    }
                }
                i += CHUNK_SIZE_AVX2;
            }
        }
        
        matches
    }
    
    #[target_feature(enable = "sse4.2")]
    unsafe fn multi_search_sse42(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        self.multi_search_fallback(text, patterns) // 簡単化実装
    }
    
    // 文字分類実装
    #[target_feature(enable = "avx512f,avx512bw")]
    unsafe fn classify_chars_avx512(&self, text: &str) -> CharClassification {
        let bytes = text.as_bytes();
        let mut ascii_count = 0;
        let mut unicode_count = 0;
        let mut whitespace_count = 0;
        let mut special_char_count = 0;
        let mut digit_count = 0;
        let mut alpha_count = 0;
        
        let mut i = 0;
        while i + CHUNK_SIZE_AVX512 <= bytes.len() {
            let chunk = _mm512_loadu_si512(bytes.as_ptr().add(i) as *const __m512i);
            
            // ASCII範囲チェック (0-127)
            let ascii_mask = _mm512_cmplt_epi8_mask(chunk, _mm512_set1_epi8(128));
            ascii_count += ascii_mask.count_ones() as usize;
            
            // 数字チェック ('0'-'9')
            let digit_ge = _mm512_cmpge_epi8_mask(chunk, _mm512_set1_epi8(b'0' as i8));
            let digit_le = _mm512_cmple_epi8_mask(chunk, _mm512_set1_epi8(b'9' as i8));
            let digit_mask = digit_ge & digit_le;
            digit_count += digit_mask.count_ones() as usize;
            
            // 空白文字チェック
            let space_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b' ' as i8));
            let tab_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\t' as i8));
            let newline_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\n' as i8));
            let cr_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\r' as i8));
            
            whitespace_count += (space_mask | tab_mask | newline_mask | cr_mask).count_ones() as usize;
            
            i += CHUNK_SIZE_AVX512;
        }
        
        // 残りのバイトを処理
        unicode_count = text.chars().count() - ascii_count;
        
        CharClassification {
            ascii_count,
            unicode_count,
            whitespace_count,
            special_char_count,
            digit_count,
            alpha_count,
        }
    }
    
    #[target_feature(enable = "avx2")]
    unsafe fn classify_chars_avx2(&self, text: &str) -> CharClassification {
        // AVX2版の実装（簡略化）
        self.classify_chars_fallback(text)
    }
    
    #[target_feature(enable = "sse4.2")]
    unsafe fn classify_chars_sse42(&self, text: &str) -> CharClassification {
        // SSE版の実装（簡略化）
        self.classify_chars_fallback(text)
    }
    
    // 行末正規化実装
    #[target_feature(enable = "avx512f,avx512bw")]
    unsafe fn normalize_endings_avx512(&self, text: &str) -> String {
        let bytes = text.as_bytes();
        let mut result = Vec::with_capacity(text.len());
        
        let mut i = 0;
        while i + CHUNK_SIZE_AVX512 <= bytes.len() {
            let chunk = _mm512_loadu_si512(bytes.as_ptr().add(i) as *const __m512i);
            
            // \r\n, \r, \n の検出
            let cr_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\r' as i8));
            let lf_mask = _mm512_cmpeq_epi8_mask(chunk, _mm512_set1_epi8(b'\n' as i8));
            
            if cr_mask == 0 && lf_mask == 0 {
                // 行末文字がない場合はそのままコピー
                result.extend_from_slice(&bytes[i..i + CHUNK_SIZE_AVX512]);
            } else {
                // 行末文字がある場合は個別処理
                self.process_line_endings(&bytes[i..i + CHUNK_SIZE_AVX512], &mut result);
            }
            
            i += CHUNK_SIZE_AVX512;
        }
        
        // 残りのバイトを処理
        self.process_line_endings(&bytes[i..], &mut result);
        String::from_utf8_unchecked(result)
    }
    
    #[target_feature(enable = "avx2")]
    unsafe fn normalize_endings_avx2(&self, text: &str) -> String {
        // AVX2版の実装（簡略化）
        self.normalize_endings_fallback(text)
    }
    
    #[target_feature(enable = "sse4.2")]
    unsafe fn normalize_endings_sse42(&self, text: &str) -> String {
        // SSE版の実装（簡略化）
        self.normalize_endings_fallback(text)
    }
}

// ARM NEON実装
#[cfg(target_arch = "aarch64")]
impl EnhancedSIMDProcessor {
    #[target_feature(enable = "neon")]
    unsafe fn escape_html_neon(&self, input: &str) -> String {
        let bytes = input.as_bytes();
        let mut result = Vec::with_capacity(input.len() * 2);
        
        let mut i = 0;
        let len = bytes.len();
        
        while i + CHUNK_SIZE_NEON <= len {
            let chunk = vld1q_u8(bytes.as_ptr().add(i));
            
            let lt_cmp = vceqq_u8(chunk, vdupq_n_u8(b'<'));
            let gt_cmp = vceqq_u8(chunk, vdupq_n_u8(b'>'));
            let amp_cmp = vceqq_u8(chunk, vdupq_n_u8(b'&'));
            let quote_cmp = vceqq_u8(chunk, vdupq_n_u8(b'"'));
            let apos_cmp = vceqq_u8(chunk, vdupq_n_u8(b'\''));
            
            let special_mask = vorrq_u8(
                vorrq_u8(
                    vorrq_u8(lt_cmp, gt_cmp),
                    vorrq_u8(amp_cmp, quote_cmp)
                ),
                apos_cmp
            );
            
            let mask_array: [u8; 16] = std::mem::transmute(special_mask);
            let has_special = mask_array.iter().any(|&b| b != 0);
            
            if !has_special {
                result.extend_from_slice(&bytes[i..i + CHUNK_SIZE_NEON]);
            } else {
                self.process_special_chars_neon(&bytes[i..i + CHUNK_SIZE_NEON], &mask_array, &mut result);
            }
            
            i += CHUNK_SIZE_NEON;
        }
        
        self.process_remaining_bytes(&bytes[i..], &mut result);
        String::from_utf8_unchecked(result)
    }
    
    fn process_special_chars_neon(&self, chunk: &[u8], mask_array: &[u8; 16], result: &mut Vec<u8>) {
        for (j, &byte) in chunk.iter().enumerate() {
            if mask_array[j] != 0 {
                match byte {
                    b'<' => result.extend_from_slice(b"&lt;"),
                    b'>' => result.extend_from_slice(b"&gt;"),
                    b'&' => result.extend_from_slice(b"&amp;"),
                    b'"' => result.extend_from_slice(b"&quot;"),
                    b'\'' => result.extend_from_slice(b"&#39;"),
                    _ => result.push(byte),
                }
            } else {
                result.push(byte);
            }
        }
    }
    
    #[target_feature(enable = "neon")]
    unsafe fn multi_search_neon(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        // NEON版マルチ検索（簡略化実装）
        self.multi_search_fallback(text, patterns)
    }
    
    #[target_feature(enable = "neon")]
    unsafe fn classify_chars_neon(&self, text: &str) -> CharClassification {
        // NEON版文字分類（簡略化実装）
        self.classify_chars_fallback(text)
    }
    
    #[target_feature(enable = "neon")]
    unsafe fn normalize_endings_neon(&self, text: &str) -> String {
        // NEON版行末正規化（簡略化実装）
        self.normalize_endings_fallback(text)
    }
}

// 共通のフォールバック実装
impl EnhancedSIMDProcessor {
    fn escape_html_fallback(&self, input: &str) -> String {
        let mut result = Vec::with_capacity(input.len() * 2);
        let bytes = input.as_bytes();
        
        for &byte in bytes {
            match byte {
                b'<' => result.extend_from_slice(b"&lt;"),
                b'>' => result.extend_from_slice(b"&gt;"),
                b'&' => result.extend_from_slice(b"&amp;"),
                b'"' => result.extend_from_slice(b"&quot;"),
                b'\'' => result.extend_from_slice(b"&#39;"),
                _ => result.push(byte),
            }
        }
        
        unsafe { String::from_utf8_unchecked(result) }
    }
    
    fn multi_search_fallback(&self, text: &str, patterns: &[&str]) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        
        for pattern in patterns {
            let mut start = 0;
            while let Some(pos) = text[start..].find(pattern) {
                let absolute_pos = start + pos;
                matches.push(PatternMatch {
                    pattern: pattern.to_string(),
                    start: absolute_pos,
                    end: absolute_pos + pattern.len(),
                    content: pattern.to_string(),
                });
                start = absolute_pos + 1;
            }
        }
        
        matches
    }
    
    fn classify_chars_fallback(&self, text: &str) -> CharClassification {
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
        
        CharClassification {
            ascii_count,
            unicode_count,
            whitespace_count,
            special_char_count,
            digit_count,
            alpha_count,
        }
    }
    
    fn normalize_endings_fallback(&self, text: &str) -> String {
        text.replace("\r\n", "\n").replace('\r', "\n")
    }
    
    fn process_remaining_bytes(&self, remaining: &[u8], result: &mut Vec<u8>) {
        for &byte in remaining {
            match byte {
                b'<' => result.extend_from_slice(b"&lt;"),
                b'>' => result.extend_from_slice(b"&gt;"),
                b'&' => result.extend_from_slice(b"&amp;"),
                b'"' => result.extend_from_slice(b"&quot;"),
                b'\'' => result.extend_from_slice(b"&#39;"),
                _ => result.push(byte),
            }
        }
    }
    
    fn process_line_endings(&self, chunk: &[u8], result: &mut Vec<u8>) {
        let mut i = 0;
        while i < chunk.len() {
            match chunk[i] {
                b'\r' => {
                    if i + 1 < chunk.len() && chunk[i + 1] == b'\n' {
                        // \r\n -> \n
                        result.push(b'\n');
                        i += 2;
                    } else {
                        // \r -> \n
                        result.push(b'\n');
                        i += 1;
                    }
                }
                b'\n' => {
                    result.push(b'\n');
                    i += 1;
                }
                byte => {
                    result.push(byte);
                    i += 1;
                }
            }
        }
    }
    
    fn matches_pattern_at(&self, text: &str, pos: usize, pattern: &str) -> bool {
        if pos + pattern.len() > text.len() {
            return false;
        }
        
        text[pos..pos + pattern.len()] == *pattern
    }
}

// 統計実装
impl SIMDOperationStats {
    pub fn throughput_mbps(&self) -> f64 {
        if self.processing_time_ns == 0 {
            return 0.0;
        }
        let seconds = self.processing_time_ns as f64 / 1_000_000_000.0;
        let megabytes = self.bytes_processed as f64 / (1024.0 * 1024.0);
        megabytes / seconds
    }
    
    pub fn bytes_per_second(&self) -> f64 {
        if self.processing_time_ns == 0 {
            return 0.0;
        }
        let seconds = self.processing_time_ns as f64 / 1_000_000_000.0;
        self.bytes_processed as f64 / seconds
    }
}

impl SIMDPerformanceStats {
    pub fn new() -> Self {
        Self {
            total_operations: 0,
            total_bytes_processed: 0,
            total_processing_time_ns: 0,
            average_throughput_mbps: 0.0,
            simd_type: SIMDType::Fallback,
        }
    }
    
    pub fn add_operation(&mut self, stats: SIMDOperationStats) {
        self.total_operations += 1;
        self.total_bytes_processed += stats.bytes_processed;
        self.total_processing_time_ns += stats.processing_time_ns;
        self.simd_type = stats.simd_type;
        self.calculate_average_throughput();
    }
    
    fn calculate_average_throughput(&mut self) {
        if self.total_processing_time_ns > 0 {
            let seconds = self.total_processing_time_ns as f64 / 1_000_000_000.0;
            let megabytes = self.total_bytes_processed as f64 / (1024.0 * 1024.0);
            self.average_throughput_mbps = megabytes / seconds;
        }
    }
    
    pub fn generate_report(&self) -> String {
        format!(
            "Enhanced SIMD Performance Report:\n\
             - SIMD Type: {:?}\n\
             - Total Operations: {}\n\
             - Bytes Processed: {} ({:.2} MB)\n\
             - Total Processing Time: {:.2} ms\n\
             - Average Throughput: {:.2} MB/s\n\
             - Efficiency Rating: {}",
            self.simd_type,
            self.total_operations,
            self.total_bytes_processed,
            self.total_bytes_processed as f64 / (1024.0 * 1024.0),
            self.total_processing_time_ns as f64 / 1_000_000.0,
            self.average_throughput_mbps,
            self.efficiency_rating()
        )
    }
    
    fn efficiency_rating(&self) -> &str {
        match self.average_throughput_mbps {
            x if x > 1000.0 => "Excellent",
            x if x > 500.0 => "Very Good",
            x if x > 200.0 => "Good",
            x if x > 100.0 => "Fair",
            _ => "Needs Improvement",
        }
    }
}

impl Default for EnhancedSIMDProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    
    #[test]
    fn test_enhanced_processor_creation() {
        let processor = EnhancedSIMDProcessor::new();
        let caps = processor.capabilities();
        
        println!("Enhanced SIMD capabilities detected:");
        println!("  AVX-512: {}", caps.avx512_available);
        println!("  AVX2: {}", caps.avx2_available);
        println!("  SSE4.2: {}", caps.sse42_available);
        println!("  NEON: {}", caps.neon_available);
        println!("  BMI: {}", caps.bmi_available);
        println!("Selected: {:?}", processor.selected_simd());
    }
    
    #[test]
    fn test_html_escape_comprehensive() {
        let processor = EnhancedSIMDProcessor::new();
        let fallback_processor = EnhancedSIMDProcessor::with_fallback();
        
        let test_cases = vec![
            "",
            "no special chars",
            "<>&\"'",
            "Hello <world> & \"quotes\" with 'apostrophes'",
            "Mixed content: <script>alert('xss')</script> & safe text",
            "Long text ".repeat(1000) + " with <special> & \"chars\"",
        ];
        
        for input in test_cases {
            let simd_result = processor.escape_html_fast(&input);
            let fallback_result = fallback_processor.escape_html_fast(&input);
            
            assert_eq!(simd_result, fallback_result, "Results must match for input: {}", input);
            
            // 基本的な変換の確認
            if input.contains('<') {
                assert!(simd_result.contains("&lt;"));
            }
            if input.contains('>') {
                assert!(simd_result.contains("&gt;"));
            }
            if input.contains('&') {
                assert!(simd_result.contains("&amp;"));
            }
            if input.contains('"') {
                assert!(simd_result.contains("&quot;"));
            }
            if input.contains('\'') {
                assert!(simd_result.contains("&#39;"));
            }
        }
    }
    
    #[test]
    fn test_performance_comparison() {
        let simd_processor = EnhancedSIMDProcessor::new();
        let fallback_processor = EnhancedSIMDProcessor::with_fallback();
        
        let large_input = "Hello <world> & \"quotes\" with 'apostrophes'! ".repeat(10000);
        
        // SIMD version
        let start = Instant::now();
        let simd_result = simd_processor.escape_html_fast(&large_input);
        let simd_time = start.elapsed();
        
        // Fallback version
        let start = Instant::now();
        let fallback_result = fallback_processor.escape_html_fast(&large_input);
        let fallback_time = start.elapsed();
        
        // 結果は同じでなければならない
        assert_eq!(simd_result, fallback_result);
        
        println!("Performance comparison for {} bytes:", large_input.len());
        println!("  SIMD time: {:?}", simd_time);
        println!("  Fallback time: {:?}", fallback_time);
        
        if simd_time < fallback_time {
            let speedup = fallback_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
            println!("  SIMD speedup: {:.2}x", speedup);
            
            // 期待するパフォーマンス改善を確認
            if speedup > 1.0 {
                println!("  ✓ SIMD provides performance improvement!");
            }
        }
        
        // 統計の確認
        let stats = simd_processor.stats();
        println!("SIMD stats: {}", stats.generate_report());
    }
    
    #[test]
    fn test_multi_pattern_search() {
        let processor = EnhancedSIMDProcessor::new();
        let text = "This **bold** text has *italic* and `code` elements.";
        let patterns = &["**", "*", "`", "bold", "italic"];
        
        let matches = processor.multi_pattern_search(text, patterns);
        
        assert!(!matches.is_empty());
        
        // 基本的なマッチの確認
        let bold_matches: Vec<_> = matches.iter()
            .filter(|m| m.pattern == "**")
            .collect();
        assert_eq!(bold_matches.len(), 2); // 開始と終了
        
        println!("Found {} pattern matches", matches.len());
        for match_result in &matches {
            println!("  Pattern '{}' at {}..{}", 
                match_result.pattern, match_result.start, match_result.end);
        }
    }
    
    #[test]
    fn test_char_classification() {
        let processor = EnhancedSIMDProcessor::new();
        let text = "Hello 世界! 123 \t\n<>&\"";
        
        let classification = processor.classify_chars_fast(text);
        
        println!("Character classification for '{}':", text);
        println!("  ASCII: {}", classification.ascii_count);
        println!("  Unicode: {}", classification.unicode_count);
        println!("  Whitespace: {}", classification.whitespace_count);
        println!("  Special: {}", classification.special_char_count);
        println!("  Digits: {}", classification.digit_count);
        println!("  Alpha: {}", classification.alpha_count);
        
        // 基本的な期待値の確認
        assert!(classification.ascii_count > 0);
        assert!(classification.unicode_count > 0); // 「世界」
        assert!(classification.digit_count >= 3); // "123"
        assert!(classification.whitespace_count > 0);
    }
    
    #[test]
    fn test_line_ending_normalization() {
        let processor = EnhancedSIMDProcessor::new();
        
        let test_cases = vec![
            ("Unix\nstyle", "Unix\nstyle"),
            ("Windows\r\nstyle", "Windows\nstyle"),
            ("Old Mac\rstyle", "Old Mac\nstyle"),
            ("Mixed\r\nand\nand\r", "Mixed\nand\nand\n"),
        ];
        
        for (input, expected) in test_cases {
            let result = processor.normalize_line_endings(input);
            assert_eq!(result, expected, "Failed for input: {:?}", input);
        }
    }
    
    #[test]
    fn test_unicode_safety() {
        let processor = EnhancedSIMDProcessor::new();
        let unicode_text = "こんにちは <世界> & \"テスト\" 🌍";
        
        let result = processor.escape_html_fast(unicode_text);
        
        // Unicode文字が保持されることを確認
        assert!(result.contains("こんにちは"));
        assert!(result.contains("テスト"));
        assert!(result.contains("🌍"));
        
        // HTMLエスケープが正しく動作することを確認
        assert!(result.contains("&lt;世界&gt;"));
        assert!(result.contains("&amp;"));
        assert!(result.contains("&quot;"));
    }
    
    #[test]
    fn test_edge_cases() {
        let processor = EnhancedSIMDProcessor::new();
        
        // エッジケースのテスト
        assert_eq!(processor.escape_html_fast(""), "");
        assert_eq!(processor.escape_html_fast("a"), "a");
        assert_eq!(processor.escape_html_fast("<"), "&lt;");
        assert_eq!(processor.escape_html_fast("<<>>"), "&lt;&lt;&gt;&gt;");
        
        // 大量の同一文字
        let many_lt = "<".repeat(1000);
        let expected = "&lt;".repeat(1000);
        assert_eq!(processor.escape_html_fast(&many_lt), expected);
    }
}
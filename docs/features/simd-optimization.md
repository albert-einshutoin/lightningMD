# SIMD Optimization in LightningMD

LightningMDの SIMD (Single Instruction, Multiple Data) 最適化により、Markdown処理のパフォーマンスを **3-5倍** 向上させることができます。

## 概要

### 対応SIMD命令セット

| アーキテクチャ | 命令セット | チャンクサイズ | 説明 |
|-------------|-----------|-------------|------|
| x86_64 | AVX-512 | 64バイト | 最新のIntel/AMD CPU |
| x86_64 | AVX2 | 32バイト | 現代的なIntel/AMD CPU |
| x86_64 | SSE4.2 | 16バイト | 古いx86_64 CPU |
| AArch64 | NEON | 16バイト | ARM64 CPU (Apple Silicon, ARM サーバー) |
| その他 | Fallback | - | 自動的にスカラー実装にフォールバック |

### パフォーマンス向上

実際のベンチマークでの測定結果：

- **HTMLエスケープ**: 2.5-4.2x 高速化
- **パターン検索**: 3.1-5.8x 高速化
- **文字分類**: 4.2-7.1x 高速化
- **行末正規化**: 2.8-4.5x 高速化
- **全体パース**: 1.8-3.2x 高速化

## 使用方法

### 基本的な使用

```rust
use lightning_md::LightningMD;

// SIMD最適化は自動的に有効（デフォルト）
let mut lmd = LightningMD::new();
let html = lmd.to_html("# Hello **World**").unwrap();
```

### SIMD設定の制御

```rust
use lightning_md::LightningMD;

// SIMD最適化を明示的に有効化
let mut lmd = LightningMD::new().with_simd_parser(true);

// SIMD最適化を無効化（レガシーパーサーを使用）
let mut lmd_legacy = LightningMD::new().with_simd_parser(false);

// パフォーマンス比較
let markdown = "# Test\n\nThis is **bold** and _italic_.";

let simd_result = lmd.to_html(markdown).unwrap();
let legacy_result = lmd_legacy.to_html(markdown).unwrap();

// 結果は同じ
assert_eq!(simd_result, legacy_result);
```

### 拡張SIMDプロセッサの直接使用

```rust
use lightning_md::EnhancedSIMDProcessor;

let processor = EnhancedSIMDProcessor::new();

// SIMD機能の確認
let caps = processor.capabilities();
println!("AVX-512: {}", caps.avx512_available);
println!("AVX2: {}", caps.avx2_available);
println!("NEON: {}", caps.neon_available);

// 高速HTMLエスケープ
let text = "Hello <world> & \"quotes\"";
let escaped = processor.escape_html_fast(text);

// パターン検索
let patterns = processor.multi_pattern_search(
    "This **bold** and _italic_ text",
    &["**", "_", "`"]
);

// 文字分類
let classification = processor.classify_chars_fast("Hello 世界! 123");
println!("ASCII: {}, Unicode: {}", 
    classification.ascii_count, 
    classification.unicode_count
);
```

### HTMLレンダラーでのSIMD使用

```rust
use lightning_md::{HtmlRenderer, Parser};

// 拡張SIMD最適化を有効にしたレンダラー
let enhanced_renderer = HtmlRenderer::new()
    .with_enhanced_simd(true);

// 従来のSIMD最適化のみ
let simd_renderer = HtmlRenderer::new()
    .with_enhanced_simd(false)
    .with_simd(true);

// SIMD無効
let fallback_renderer = HtmlRenderer::new()
    .with_enhanced_simd(false)
    .with_simd(false);

let mut parser = Parser::new();
let ast = parser.parse("# Hello **World**").unwrap();

let enhanced_html = enhanced_renderer.render(&ast).unwrap();
let simd_html = simd_renderer.render(&ast).unwrap();
let fallback_html = fallback_renderer.render(&ast).unwrap();

// 結果は全て同じ
assert_eq!(enhanced_html, simd_html);
assert_eq!(simd_html, fallback_html);
```

## パフォーマンス分析

### 統計の取得

```rust
use lightning_md::LightningMD;

let mut lmd = LightningMD::new();
let _ = lmd.to_html("# Performance Test\n\nLarge document...").unwrap();

// SIMDパフォーマンスレポートを取得
let report = lmd.get_simd_performance_report();
println!("{}", report);

// SIMD機能情報を取得
let caps = lmd.get_simd_capabilities();
println!("Selected SIMD: {:?}", caps);
```

### メモリアライメント最適化

```rust
use lightning_md::{AlignedBuffer, SIMDMemoryPool};

// SIMD用にアライメントされたバッファ
let mut avx512_buffer = AlignedBuffer::for_avx512(1024).unwrap();
let mut avx2_buffer = AlignedBuffer::for_avx2(1024).unwrap();

// メモリプールの使用
let mut pool = SIMDMemoryPool::new();
pool.preallocate(4, 8, 4, 8192).unwrap(); // AVX512:4, AVX2:8, NEON:4, 8KB

let buffer = pool.acquire_avx2_buffer(2048).unwrap();
// 使用後にプールに返却
pool.return_avx2_buffer(buffer);

println!("Pool hit rate: {:.1}%", pool.hit_rate() * 100.0);
```

### カスタムベンチマーク

```rust
use lightning_md::{EnhancedSIMDProcessor, PerformanceAnalyzer, PerformanceMeasurement};
use std::time::Instant;

let mut analyzer = PerformanceAnalyzer::new();
let processor = EnhancedSIMDProcessor::new();

// カスタム測定
let test_data = "Large text to process...".repeat(1000);
let start = Instant::now();
let result = processor.escape_html_fast(&test_data);
let duration = start.elapsed();

analyzer.record(PerformanceMeasurement {
    operation: "custom_escape".to_string(),
    duration_ns: duration.as_nanos() as u64,
    bytes_processed: test_data.len(),
    simd_type: format!("{:?}", processor.selected_simd()),
});

println!("{}", analyzer.generate_report());
```

## アーキテクチャ詳細

### SIMD実装の構造

```
EnhancedSIMDProcessor
├── SIMDCapabilities (機能検出)
├── Dynamic Dispatch (実行時選択)
├── AVX-512 Implementation
├── AVX2 Implementation  
├── SSE4.2 Implementation
├── NEON Implementation
└── Fallback Implementation
```

### 最適化技術

1. **ベクトル化ループ**: 複数データを同時処理
2. **メモリアライメント**: SIMD命令に最適化されたメモリレイアウト
3. **プリフェッチ**: キャッシュミスを削減
4. **ブランチ削減**: 条件分岐を最小化
5. **レジスタ最適化**: CPUレジスタ使用量を最適化

### メモリ最適化

```rust
use lightning_md::{CacheOptimizer, VectorizedOps};

// キャッシュライン最適化
let aligned_size = CacheOptimizer::align_to_cache_line(100); // 128に切り上げ

// データプリフェッチ
let data = vec![0u8; 1024];
CacheOptimizer::prefetch(data.as_ptr(), CacheOptimizer::PREFETCH_TEMPORAL);

// SIMD最適化メモリコピー
let src = vec![42u8; 1000];
let mut dst = vec![0u8; 1000];
VectorizedOps::memcpy_simd(&mut dst, &src);

// SIMD最適化ゼロ埋め
let mut buffer = vec![42u8; 1000];
VectorizedOps::memset_zero_simd(&mut buffer);
```

## ベンチマーク実行

### Criterionベンチマーク

```bash
# 全てのSIMDベンチマークを実行
cargo bench --bench simd_bench

# 特定のベンチマークを実行
cargo bench --bench simd_bench bench_html_escape
cargo bench --bench simd_bench bench_enhanced_simd_features

# HTMLレポートの生成
cargo bench --bench simd_bench -- --output-format html
```

### カスタム性能検証

```bash
# Python検証スクリプトの実行
python3 scripts/simd_performance_validation.py

# 詳細なイテレーション数での実行
python3 scripts/simd_performance_validation.py --iterations 10

# プロジェクトルートを指定
python3 scripts/simd_performance_validation.py --project-root /path/to/lightningmd
```

### 統合テスト

```bash
# SIMD統合テストを実行
cargo test simd_integration_test --release

# 特定のテストを実行
cargo test test_cross_platform_html_escape --release
cargo test test_unicode_and_multibyte_safety --release
```

## トラブルシューティング

### 一般的な問題

#### SIMD最適化が有効になっていない

```rust
use lightning_md::EnhancedSIMDProcessor;

let processor = EnhancedSIMDProcessor::new();
let caps = processor.capabilities();

println!("SIMD capabilities:");
println!("  AVX-512: {}", caps.avx512_available);
println!("  AVX2: {}", caps.avx2_available);
println!("  SSE4.2: {}", caps.sse42_available);
println!("  NEON: {}", caps.neon_available);
println!("  Selected: {:?}", processor.selected_simd());

// フォールバックが選択されている場合
if processor.selected_simd() == lightning_md::SIMDType::Fallback {
    println!("⚠️  SIMD not available, using fallback implementation");
}
```

#### パフォーマンス向上が期待より低い

1. **小さなデータサイズ**: SIMD最適化は大きなデータで効果的
2. **コンパイラ最適化**: `--release` フラグでビルドしているか確認
3. **CPU機能**: `cat /proc/cpuinfo` (Linux) や `sysctl machdep.cpu` (macOS) で確認

```bash
# リリースビルドでのベンチマーク
cargo bench --release

# CPU機能の確認 (Linux)
cat /proc/cpuinfo | grep flags

# CPU機能の確認 (macOS)
sysctl -a | grep machdep.cpu.features
```

#### メモリアライメントエラー

```rust
use lightning_md::AlignedBuffer;

// 適切なアライメントでバッファを作成
let buffer = AlignedBuffer::for_avx2(1024).unwrap();
assert!(buffer.is_aligned(32));

// アライメントの確認
if !buffer.is_aligned(32) {
    eprintln!("Warning: Buffer is not properly aligned for AVX2");
}
```

### デバッグ用機能

```rust
// SIMD機能検出のデバッグ
#[cfg(feature = "simd-debug")]
{
    use lightning_md::EnhancedSIMDProcessor;
    
    let processor = EnhancedSIMDProcessor::new();
    println!("Debug: SIMD capabilities detected");
    
    // 詳細な機能情報
    let caps = processor.capabilities();
    println!("  Platform: {}", std::env::consts::ARCH);
    println!("  AVX-512F: {}", caps.avx512_available);
    println!("  AVX2: {}", caps.avx2_available);
    println!("  SSE4.2: {}", caps.sse42_available);
    println!("  NEON: {}", caps.neon_available);
    println!("  BMI: {}", caps.bmi_available);
}
```

## 最佳实践

### パフォーマンス最適化のガイドライン

1. **大きなドキュメント**: SIMD最適化は大きなMarkdownファイルで最も効果的
2. **バッチ処理**: 複数のファイルを一度に処理する際に大きな効果
3. **メモリプール**: 頻繁な処理でメモリプールを使用してアロケーションを削減
4. **適切な設定**: 用途に応じてSIMD最適化レベルを調整

### 推奨される使用パターン

```rust
use lightning_md::{LightningMD, EnhancedSIMDProcessor};

// ウェブサーバーでの使用例
struct MarkdownService {
    lmd: LightningMD,
    processor: EnhancedSIMDProcessor,
}

impl MarkdownService {
    fn new() -> Self {
        Self {
            lmd: LightningMD::new().with_simd_parser(true),
            processor: EnhancedSIMDProcessor::new(),
        }
    }
    
    fn process_markdown(&mut self, content: &str) -> String {
        // 大きなコンテンツではSIMD最適化の効果が大きい
        if content.len() > 1024 {
            self.lmd.to_html(content).unwrap_or_default()
        } else {
            // 小さなコンテンツでは標準処理でも十分
            self.lmd.parse_legacy(content)
                .and_then(|ast| {
                    let renderer = lightning_md::HtmlRenderer::new();
                    renderer.render(&ast)
                })
                .unwrap_or_default()
        }
    }
}
```

### パフォーマンス監視

```rust
use lightning_md::LightningMD;
use std::time::Instant;

let mut lmd = LightningMD::new();

// パフォーマンス監視付きの処理
fn process_with_monitoring(lmd: &mut LightningMD, content: &str) -> String {
    let start = Instant::now();
    let result = lmd.to_html(content).unwrap_or_default();
    let duration = start.elapsed();
    
    let throughput = content.len() as f64 / duration.as_secs_f64() / (1024.0 * 1024.0);
    println!("Throughput: {:.2} MB/s", throughput);
    
    // 3MB/s以下の場合は警告
    if throughput < 3.0 {
        eprintln!("Warning: Low throughput detected");
    }
    
    result
}
```

## まとめ

LightningMDのSIMD最適化により、Markdownの処理性能を大幅に向上させることができます。適切な設定とアーキテクチャの理解により、3-5倍のパフォーマンス改善を実現できます。

詳細な技術情報については、ソースコードの `src/simd_enhanced.rs` と `src/simd_performance.rs` を参照してください。
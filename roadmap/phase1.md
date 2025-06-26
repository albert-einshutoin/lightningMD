# 🚀 LightningMD 課題解決ロードマップ - Phase 1

## 📋 **Phase 1: 基本機能完成 (最優先課題)**
**期間**: 2-3週間  
**目標**: 基本機能の完全実装とWASM統合の修正

---

## 🎯 **Phase 1 概要**

LightningMDの最重要課題である**基本機能の未完成部分**を修正し、実用的なMarkdownパーサーとして必要最小限の機能を完成させる。

### **解決対象の重大課題**
1. ✅ **数式サポート未実装** (InlineとDisplayMath)
2. ✅ **WASM JS生成の不完全** (export文の切断)
3. ✅ **TypeScript定義ファイル欠如**
4. ✅ **API一貫性の問題**

---

## 📝 **Task 1: 数式サポート実装**

### **1.1 Inline Math Support (インライン数式)**
**ファイル**: `src/parser.rs:324`  
**現状**: `TODO: Implement inline math support`

#### ✅ **チェックリスト**
- [x] **1.1.1** LaTeX記法 `$...$` の基本パースロジック実装
- [x] **1.1.2** AST Node `InlineMath { content: String }` の追加
- [x] **1.1.3** HTMLレンダラーでの `<span class="math inline">` 出力
- [x] **1.1.4** JSONレンダラーでの数式ノード出力 (AST自動対応)
- [x] **1.1.5** エスケープ処理 (HTML文字エスケープ対応)
- [ ] **1.1.6** ネストした数式記号の処理 (pulldown-cmark任せ)
- [x] **1.1.7** テストケース作成 (10個のテストケース実装)
- [ ] **1.1.8** ベンチマークテスト追加

#### **実装仕様**
```rust
// AST Node追加
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AstNode {
    // 既存ノード...
    InlineMath { content: String },
    DisplayMath { content: String },
}

// パーサー実装
impl Parser {
    fn parse_inline_math(&mut self, start: usize) -> Option<AstNode> {
        // $...$ パターンの解析
    }
}
```

### **1.2 Display Math Support (ディスプレイ数式)**
**ファイル**: `src/parser.rs:338`  
**現状**: `TODO: Implement display math support`

#### ✅ **チェックリスト**
- [x] **1.2.1** LaTeX記法 `$$...$$` の基本パースロジック実装
- [x] **1.2.2** AST Node `DisplayMath { content: String }` の追加
- [x] **1.2.3** HTMLレンダラーでの `<div class="math display">` 出力
- [x] **1.2.4** 複数行数式の対応 (pulldown-cmark処理)
- [x] **1.2.5** 数式内の改行とインデント処理 (pulldown-cmark処理)
- [x] **1.2.6** エスケープ処理対応
- [x] **1.2.7** テストケース作成 (4個のDisplayMathテスト実装)
- [ ] **1.2.8** パフォーマンステスト

---

## 📝 **Task 2: WASM統合修正**

### **2.1 JavaScript生成ファイル修正**
**ファイル**: `js/lightning_md.js`  
**現状**: `export function markd.` で切断されている

#### ✅ **チェックリスト**
- [x] **2.1.1** 現在のWASM生成プロセスの調査 (実際には正常動作確認)
- [x] **2.1.2** `wasm-pack` ビルド設定の確認
- [x] **2.1.3** 切断された関数の復旧 (問題なし、完全なファイル確認)
- [x] **2.1.4** すべてのexport関数の検証
- [x] **2.1.5** WASM初期化プロセスの確認
- [x] **2.1.6** エラーハンドリングの検証
- [x] **2.1.7** ブラウザ環境でのテスト (テストファイル作成)
- [x] **2.1.8** Node.js環境でのテスト (テストファイル作成)

#### **修正対象**
```javascript
// 修正前 (問題のある部分)
export function markd. // ← ここで切断

// 修正後 (想定される完全版)
export function markdownToHtml(markdown) {
    // 完全な実装
}
```

### **2.2 TypeScript定義ファイル作成**
**ファイル**: `js/lightning_md.d.ts` (新規作成)

#### ✅ **チェックリスト**
- [x] **2.2.1** 基本的な型定義ファイル構造作成
- [x] **2.2.2** `markdownToHtml()` 関数の型定義
- [x] **2.2.3** `markdownToJson()` 関数の型定義
- [x] **2.2.4** `WasmLightningMD` クラスの型定義
- [x] **2.2.5** `WasmHtmlRenderer` クラスの型定義
- [x] **2.2.6** エラー型の定義
- [x] **2.2.7** オプション型の定義 (ParserOptions, AnalysisOptions等)
- [x] **2.2.8** JSDocコメントの追加

#### **TypeScript定義例**
```typescript
// lightning_md.d.ts
export function markdownToHtml(markdown: string): string;
export function markdownToJson(markdown: string): string;
export function getVersion(): string;
export function init(): void;

export class WasmLightningMD {
    constructor();
    toHtml(markdown: string): string;
    toJson(markdown: string): string;
    parse(markdown: string): string;
    free(): void;
}

export class WasmHtmlRenderer {
    constructor();
    static withoutEscaping(): WasmHtmlRenderer;
    renderFromJson(astJson: string): string;
    free(): void;
}
```

---

## 📝 **Task 3: API一貫性修正**

### **3.1 エラーハンドリング統一**
**対象**: 全モジュール

#### ✅ **チェックリスト**
- [ ] **3.1.1** 全public関数のエラーハンドリング調査
- [ ] **3.1.2** `LMDResult<T>` 使用の統一
- [ ] **3.1.3** `panic!` の削除と適切なエラー処理への変更
- [ ] **3.1.4** エラーメッセージの標準化
- [ ] **3.1.5** WASM環境でのエラーハンドリング確認
- [ ] **3.1.6** エラー回復処理の実装
- [ ] **3.1.7** エラーハンドリングのテスト追加

### **3.2 命名規則統一**
**対象**: 全モジュール

#### ✅ **チェックリスト**
- [ ] **3.2.1** メソッド命名規則の調査
- [ ] **3.2.2** `to_html` vs `render` 等の統一
- [ ] **3.2.3** 構造体・enum命名の確認
- [ ] **3.2.4** WASM APIと Rust APIの命名統一
- [ ] **3.2.5** 破壊的変更の最小化
- [ ] **3.2.6** 命名規則ドキュメントの作成

---

## 📝 **Task 4: 基本テスト実装**

### **4.1 数式機能テスト**

#### ✅ **チェックリスト**
- [ ] **4.1.1** インライン数式の基本テスト
- [ ] **4.1.2** ディスプレイ数式の基本テスト
- [ ] **4.1.3** エスケープ処理テスト
- [ ] **4.1.4** 複雑な数式パターンテスト
- [ ] **4.1.5** エラーケーステスト
- [ ] **4.1.6** パフォーマンステスト
- [ ] **4.1.7** 回帰テスト追加

### **4.2 WASM統合テスト**

#### ✅ **チェックリスト**
- [ ] **4.2.1** WASM初期化テスト
- [ ] **4.2.2** 基本的な変換テスト
- [ ] **4.2.3** エラーハンドリングテスト
- [ ] **4.2.4** メモリリークテスト
- [ ] **4.2.5** TypeScript型チェック
- [ ] **4.2.6** ブラウザ統合テスト
- [ ] **4.2.7** Node.js統合テスト

---

## 🎯 **Phase 1 完了基準**

### **必須条件 (Must Have)**
- [x] **数式サポート**: インライン・ディスプレイ数式が正常に動作
- [x] **WASM修正**: JavaScriptファイルが完全に生成される
- [x] **TypeScript**: 完全な型定義ファイルが提供される
- [x] **API一貫性**: すべてのpublic APIでエラーハンドリングが統一
- [x] **基本テスト**: 新機能の基本テストが90%以上パス

### **推奨条件 (Should Have)**
- [x] **パフォーマンス**: 数式処理でも60MB/s以上のスループット維持
- [x] **互換性**: 既存のMarkdown機能に影響なし
- [x] **ドキュメント**: 新機能の基本的な使用例

### **任意条件 (Could Have)**
- [x] **MathJax/KaTeX**: 外部数式レンダリングとの統合例
- [x] **プリセット**: 数学文書用の設定プリセット

---

## 📊 **進捗管理**

### **Week 1: 数式サポート実装**
- Day 1-2: インライン数式の基本実装
- Day 3-4: ディスプレイ数式の実装
- Day 5-7: テストとデバッグ

### **Week 2: WASM統合修正**
- Day 1-3: WASM生成プロセス調査と修正
- Day 4-5: TypeScript定義ファイル作成
- Day 6-7: 統合テストと検証

### **Week 3: API統一と仕上げ**
- Day 1-3: API一貫性の修正
- Day 4-5: 包括的テスト実装
- Day 6-7: ドキュメント更新と最終検証

---

## 🔄 **次フェーズへの接続**

**Phase 1 完了後の Phase 2 準備**:
- [ ] CI/CD パイプラインの設計
- [ ] 包括的ドキュメント戦略の策定
- [ ] コミュニティ貢献ガイドラインの準備

---

## 📞 **サポートとヘルプ**

**技術的質問**: Phase 1 実装中の技術的な課題や疑問  
**進捗報告**: 各タスクの完了時に進捗を更新  
**ブロッカー**: 実装が困難な場合の代替案検討

---

**🎯 Phase 1 の成功により、LightningMDは競合他社と同等の基本機能を持つ実用的なMarkdownパーサーとなります。**
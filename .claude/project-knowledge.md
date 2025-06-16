目的: 過去の設計判断や実装パターン、選定理由を蓄積し、新規実装・改修時に参照して一貫性・品質を担保する。

詳細記載内容
アーキテクチャ全体概要
各crateの責務図（簡易アーキテクチャ図やMarkdownでのモジュール一覧）。
データフロー：Markdown入力→AST→HTML/AST JSON→出力/キャッシュ→CLI/WASM経路。
Parser選定・設計パターン

pulldown-cmark採用理由:
性能実測値（ベンチ結果）、依存量、メンテナンス性比較。
拡張ブロック解析が必要な場合のpestやnomによる補助パーサ連携設計例。

comrak検討履歴:
機能互換性、依存サイズ、速度面の比較結果。
将来的にcomrakに切り替える場合の互換レイヤー設計例（共通ASTインターフェースの抽象化）。
ASTノード設計

ASTノード定義一覧:
enum AstNodeまたはstructの一覧、各フィールドの説明。
シリアライズ形式（serdeタグ型、バージョン互換用フィールド追加方法）。

バージョン管理:
AST仕様変更時のマイグレーション手順（旧プラグイン対応、JSONスキーマバージョン管理）。

ノード拡張方法:
カスタムノード追加フロー例、AST Visitorパターン利用例。
Renderer設計

HTMLレンダリング:
エスケープ処理の共通関数、属性値・URLエンコードルール。
CSSクラス付与方針（テーマ連携時のclass命名規則）。

AST→JSONレンダリング:
JSONスキーマ定義ファイル例（docs/json-schema/ast.json）。
streaming出力 vs 一時的Rust構造体生成→一括シリアライズの使い分け。

Plainテキストレンダリング:
テキストプレビューやDiff用途での利用シナリオと実装例。
Plugin機構詳細

Trait定義:
BlockPlugin/InlinePlugin/PostRendererなどのシグネチャ詳細（引数型、返却型、エラー処理方法）。

例:
```
pub trait BlockPlugin {
    fn name(&self) -> &str;
    fn process(&self, node: &mut AstNode) -> Result<(), LMDError>;
}
```
プラグイン登録・読み込み方法:
静的リンク方式: Cargo.tomlで依存追加、ビルド時include。設定ファイル経由読み込みフラグ。
動的ロード（検討時）: WebAssemblyベースプラグインや外部バイナリ呼び出しパターンの可否・リスク。

互換性管理:
プラグインAPIバージョン管理: SemVerルール、breaking change発生時の移行手順記載。
パフォーマンス最適化策

ベンチ結果の蓄積:
定常的に取得・保存する指標（例: sample_100kb.mdベンチ結果のJSON比較）。
CI上での閾値設定や失敗判定方法（例: ±30%超過でアラート）。

低レイヤ最適化:
String/バッファ扱い最適化、メモリアロケーション削減手法、SIMD活用検討履歴。
マルチスレッド並列処理: CLIで複数ファイル変換時のthread pool設計例、リソース制御。

WASM最適化:
wasm-opt利用手順、dead code eliminationの設定、featureフラグ細分化でバンドルサイズ削減例。
テストパターン

ユニットテストテンプレート:
parser単位: 特定Markdown断片→AST構造が正しく生成されるか。境界ケース（空、深い入れ子、特殊文字）。
renderer単位: AST→HTML/JSONの検証。サニタイズテスト。

統合テストテンプレート:
sampleフォルダにテスト用Markdownと期待HTML/AST JSONをペアで配置。CIで自動比較。

エラーケーステスト:
無効な入力（未閉じタグ、極端に深いネスト）でのエラー発生とメッセージ検証。

WASMテスト:
Node.js環境での呼び出しテスト例。ブラウザ環境向けのE2Eテスト案（CIに含める場合の手順）。
エラーハンドリングパターン

LMDError構造:
エラー種別一覧（ParseError, RenderError, PluginError, IOErrorなど）と詳細フィールド（位置情報、原因メッセージ）。
CLI出力形式: ユーザ向けメッセージテンプレート、冗長ログ（-vオプションなど）出力方針。
JSONエラー出力オプション（API呼び出し側でエラーを扱いやすくするための構造）。
ロギング・診断情報
CLI実行時のログレベル設定（標準: info、デバッグ時: debugやtraceでParserの詳細情報表示）。
WASM呼び出し時のログ出力制御（ブラウザコンソール出力の抑制・有効化オプション）。
ベンチ結果収集・保存場所やフォーマット統一ルール。
依存管理
crate依存バージョン管理方針（update頻度、セマンティックバージョニング遵守）。
npmパッケージ側依存（js wrapperライブラリ版管理、Node.js互換性）。
CI/CD・デプロイ関連知見
GitHub Actions上でのクロスビルド設定詳細、キャッシュ設定例。
npm publishスクリプト動作確認手順、エラー時対処法。
リリース時のドキュメント自動生成（CHANGELOG自動生成ツール利用例）。
環境依存・互換性注意点
Mac M1やLinux x64、Windowsでのビルド差分と回避策（例: 特定crateのビルドエラー対応）。
Node.jsバージョン依存問題の記録（例えばESMサポート状況）。
過去の大きな設計判断とその根拠
例: pulldown-cmarkベースとした理由、comrak移行断念理由、wasm最適化アプローチの選択根拠など。
将来検討項目
SIMD対応、GPU/WebGPU利用検討、リアルタイム共同編集連携案など。
外部サービス連携（例: Cloudサービスでのライブプレビューホスティング提案）。
これらは“まだ検証中”として明示し、AIに相談する際の前提情報に使える。

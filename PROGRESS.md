# ohenji 開発進捗

## 完了済み

### Phase 1: プロジェクト初期化 ✅
- [x] Tauri v2 + Svelte 5 + TypeScript プロジェクト作成
- [x] 必要なプラグイン追加（global-shortcut, clipboard-manager）
- [x] プロジェクト構成セットアップ

### Phase 2: 基本機能 ✅
- [x] グローバルホットキー（⌘⇧R）
- [x] クリップボードからテキスト取得
- [x] ポップアップウィンドウ（alwaysOnTop, decorations: false, transparent）
- [x] メニューバートレイアイコン

### Phase 3: LLM連携 ✅
- [x] Claude API連携（claude-sonnet-4-20250514）
- [x] システムプロンプト実装（目的・敬語レベル対応）
- [x] おまかせモード（簡易ヒューリスティック分析）
- [ ] ストリーミングレスポンス（現在は一括取得）

### Phase 4: UI実装 ✅
- [x] 目的選択ボタングループ（断る/調整/了承/確認/催促）
- [x] 敬語レベル選択（セグメントコントロール 1-5）
- [x] 手動入力モード切替
- [x] 返信生成＆表示
- [x] キーボードショートカット（1-5, ←→, Space, ⌘↵, Esc）
- [x] コピー機能
- [x] エラー表示

---

## 未実装

### Phase 5: 安全機能
- [ ] 推測部分のハイライト表示
- [ ] 信頼度インジケーター
- [ ] 抽出ポイント表示（依頼事項、締切、アクション）

### Phase 6: サブスク基盤
- [ ] SQLiteデータベース（テンプレート、履歴、統計）
- [ ] Lemon Squeezy ライセンス検証
- [ ] Free/Personal/Team プラン判定
- [ ] 使用回数制限

### Phase 7: スティッキネス機能
- [ ] テンプレート保存・管理
- [ ] カスタム敬語スタイル保存
- [ ] 分析ダッシュボード（月間処理数、時間節約）
- [ ] 履歴機能

### Phase 8: 仕上げ
- [ ] 設定画面（APIキー入力UI、テーマ）
- [ ] コスト最適化（Haiku vs Sonnet自動選択）
- [ ] ランディングページ
- [ ] .dmg ビルド・配布準備

---

## 技術スタック

| 項目 | 技術 |
|------|------|
| フレームワーク | Tauri v2 |
| フロントエンド | Svelte 5 + TypeScript |
| バックエンド | Rust |
| LLM | Claude API (Sonnet) |
| 配布 | .dmg (macOS) |
| 決済 | Lemon Squeezy（予定）|

---

## 起動方法

```bash
# 環境変数設定
export ANTHROPIC_API_KEY="sk-ant-..."

# 開発サーバー起動
npm run tauri dev
```

ホットキー: ⌘⇧R

---

## ファイル構成（現在）

```
ohenji/
├── src/
│   ├── App.svelte          # メインUI（全機能）
│   └── main.ts
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs          # Rust バックエンド
│   │   └── main.rs
│   ├── tauri.conf.json
│   ├── Cargo.toml
│   └── icons/
├── package.json
├── vite.config.ts
└── PROGRESS.md             # この進捗ファイル
```

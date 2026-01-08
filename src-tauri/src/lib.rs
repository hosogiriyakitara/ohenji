use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::env;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

// App state
pub struct AppState {
    pub api_key: Arc<Mutex<Option<String>>>,
}

// Claude API types
#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<ClaudeMessage>,
    system: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<ClaudeContent>,
}

#[derive(Debug, Deserialize)]
struct ClaudeContent {
    text: String,
}

// Types for reply generation
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AutoSuggestion {
    pub purpose: i32,
    pub level: i32,
    pub reason: String,
}

// Commands

#[tauri::command]
fn get_clipboard_text(app: AppHandle) -> Result<String, String> {
    app.clipboard()
        .read_text()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_to_clipboard(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard()
        .write_text(text)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn set_api_key(state: State<AppState>, key: String) -> Result<(), String> {
    let mut api_key = state.api_key.lock().map_err(|e| e.to_string())?;
    *api_key = Some(key);
    Ok(())
}

#[tauri::command]
fn get_api_key(state: State<AppState>) -> Result<Option<String>, String> {
    let api_key = state.api_key.lock().map_err(|e| e.to_string())?;
    Ok(api_key.clone())
}

#[tauri::command]
async fn analyze_text(app: AppHandle, text: String) -> Result<(), String> {
    let (purpose, level, reason) = analyze_text_simple(&text);

    let suggestion = AutoSuggestion {
        purpose,
        level,
        reason,
    };

    app.emit("auto-suggestion", suggestion)
        .map_err(|e| e.to_string())?;

    Ok(())
}

fn analyze_text_simple(text: &str) -> (i32, i32, String) {
    let text_lower = text.to_lowercase();

    let purpose = if text_lower.contains("お断り") || text_lower.contains("辞退") || text_lower.contains("できません") || text_lower.contains("難しい") {
        1
    } else if text_lower.contains("日程") || text_lower.contains("変更") || text_lower.contains("調整") || text_lower.contains("いつ") {
        2
    } else if text_lower.contains("?") || text_lower.contains("？") || text_lower.contains("ですか") || text_lower.contains("でしょうか") {
        4
    } else if text_lower.contains("お願い") || text_lower.contains("いただけ") || text_lower.contains("ご確認") || text_lower.contains("承知") {
        3
    } else if text_lower.contains("進捗") || text_lower.contains("いかが") || text_lower.contains("状況") || text_lower.contains("確認させて") {
        5
    } else {
        3
    };

    let level = if text_lower.contains("させていただ") || text_lower.contains("存じます") || text_lower.contains("ご査収") {
        5
    } else if text_lower.contains("でございます") || text_lower.contains("いただければ") || text_lower.contains("幸いです") {
        4
    } else if text_lower.contains("です") || text_lower.contains("ます") {
        3
    } else if text_lower.contains("だね") || text_lower.contains("だよ") || text_lower.contains("かな") {
        2
    } else {
        3
    };

    let purpose_name = match purpose {
        1 => "断り",
        2 => "調整",
        3 => "了承",
        4 => "確認",
        5 => "催促",
        _ => "了承",
    };

    let reason = format!("「{}」の返信が適切そうです", purpose_name);

    (purpose, level, reason)
}

#[tauri::command]
async fn generate_reply(
    app: AppHandle,
    state: State<'_, AppState>,
    original_text: String,
    purpose: i32,
    keigo_level: i32,
) -> Result<(), String> {
    // Get API key
    let api_key = {
        let key = state.api_key.lock().map_err(|e| e.to_string())?;
        key.clone()
    };

    let api_key = api_key
        .or_else(|| env::var("ANTHROPIC_API_KEY").ok())
        .ok_or("APIキーが設定されていません。環境変数 ANTHROPIC_API_KEY を設定してください。")?;

    let purpose_name = match purpose {
        1 => "丁寧にお断りする",
        2 => "日程や条件を調整・提案する",
        3 => "了承・承諾する",
        4 => "確認・質問する",
        5 => "進捗確認・リマインドする",
        _ => "適切に返信する",
    };

    let keigo_style = match keigo_level {
        1 => "カジュアル（社内チャット向け、「〜だね」「〜してね」）",
        2 => "ややカジュアル（親しい同僚向け、「〜ですね」「〜しましょう」）",
        3 => "標準的な敬語（一般的なビジネス、「〜です」「〜ます」）",
        4 => "丁寧（取引先向け、「〜でございます」「いただければ幸いです」）",
        5 => "最敬語（目上・VIP向け、「させていただく」「存じます」「ご査収」）",
        _ => "標準的な敬語",
    };

    let system_prompt = format!(r#"あなたは日本語ビジネスメール・チャットの返信作成アシスタントです。

## タスク
ユーザーが受け取ったメッセージに対する返信を生成してください。

## 返信の目的
{purpose_name}

## 敬語レベル
{keigo_style}

## ルール
1. 返信本文のみを出力（件名、署名、説明は不要）
2. 自然で実用的な文面にする
3. 指定された敬語レベルを厳守
4. 簡潔に（3-5文程度）
5. 相手のメッセージの要点を踏まえて返信
6. 「お世話になっております」などの定型挨拶は状況に応じて使用"#);

    let user_message = format!("以下のメッセージへの返信を作成してください：\n\n{}", original_text);

    // Call Claude API
    let client = reqwest::Client::new();

    let request = ClaudeRequest {
        model: "claude-sonnet-4-20250514".to_string(),
        max_tokens: 500,
        system: system_prompt,
        messages: vec![ClaudeMessage {
            role: "user".to_string(),
            content: user_message,
        }],
    };

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("Content-Type", "application/json")
        .header("x-api-key", &api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("API呼び出しエラー: {}", e))?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("APIエラー: {}", error_text));
    }

    let claude_response: ClaudeResponse = response
        .json()
        .await
        .map_err(|e| format!("レスポンス解析エラー: {}", e))?;

    let reply_text = claude_response
        .content
        .first()
        .map(|c| c.text.clone())
        .unwrap_or_else(|| "返信を生成できませんでした".to_string());

    app.emit("reply-chunk", reply_text)
        .map_err(|e| e.to_string())?;

    app.emit("reply-complete", ())
        .map_err(|e| e.to_string())?;

    Ok(())
}

// Window management
fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();

        if let Ok(text) = app.clipboard().read_text() {
            let _ = app.emit("clipboard-text", text);
        }
    }
}

// Setup functions
fn setup_global_shortcut(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyR);
    let app_handle = app.clone();

    app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, _event| {
        show_window(&app_handle);
    })?;

    println!("Global shortcut registered: Cmd+Shift+R");
    Ok(())
}

fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let show_item = MenuItem::with_id(app, "show", "ohenjiを開く (⌘⇧R)", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

    let icon_bytes = include_bytes!("../icons/icon.png");
    let icon = tauri::image::Image::from_bytes(icon_bytes)?;

    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("ohenji - 日本語ビジネス返信")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_window(app),
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click { .. } = event {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(AppState {
            api_key: Arc::new(Mutex::new(None)),
        })
        .invoke_handler(tauri::generate_handler![
            get_clipboard_text,
            copy_to_clipboard,
            hide_window,
            analyze_text,
            generate_reply,
            set_api_key,
            get_api_key,
        ])
        .setup(|app| {
            if let Err(e) = setup_global_shortcut(app.handle()) {
                eprintln!("Failed to setup global shortcut: {}", e);
            }

            if let Err(e) = setup_tray(app.handle()) {
                eprintln!("Failed to setup tray: {}", e);
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

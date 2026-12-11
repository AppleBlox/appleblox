use std::io::Write;
use std::process::{Command, Stdio};
use tauri::{Manager, Runtime};

#[derive(serde::Serialize)]
struct ExecutionResult {
    std_out: String,
    std_err: String,
    exit_code: i32,
}

#[tauri::command]
fn execute_command(
    command: String,
    args: Vec<String>,
    cwd: Option<String>,
    background: Option<bool>,
) -> Result<ExecutionResult, String> {
    let mut process = Command::new(command);
    process.args(args).stdin(Stdio::null());
    if let Some(cwd) = cwd {
        process.current_dir(cwd);
    }

    if background == Some(true) {
        process
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = process.spawn().map_err(|error| error.to_string())?;
        return Ok(ExecutionResult {
            std_out: String::new(),
            std_err: String::new(),
            exit_code: child.id() as i32,
        });
    }

    let output = process.output().map_err(|error| error.to_string())?;
    Ok(ExecutionResult {
        std_out: String::from_utf8_lossy(&output.stdout).to_string(),
        std_err: String::from_utf8_lossy(&output.stderr).to_string(),
        exit_code: output.status.code().unwrap_or(-1),
    })
}

#[tauri::command]
fn get_platform() -> String {
    std::env::consts::OS.to_string()
}

#[tauri::command]
fn get_environment_value(name: String) -> Option<String> {
    std::env::var(name).ok()
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| error.to_string())
}

#[tauri::command]
fn write_text_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(path, contents).map_err(|error| error.to_string())
}

#[tauri::command]
fn exit_app<R: Runtime>(app: tauri::AppHandle<R>, code: i32) {
    app.exit(code);
}

#[tauri::command]
fn create_directory(path: String) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| error.to_string())
}

#[tauri::command]
fn read_binary_file(path: String) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    Ok(STANDARD.encode(bytes))
}

#[tauri::command]
fn write_binary_file(path: String, contents: String) -> Result<(), String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let bytes = STANDARD
        .decode(contents)
        .map_err(|error| error.to_string())?;
    std::fs::write(path, bytes).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_stats(path: String) -> Result<serde_json::Value, String> {
    let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
    let created = metadata.created().ok();
    let modified = metadata.modified().ok();
    Ok(serde_json::json!({
        "createdAt": created.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|duration| duration.as_millis()).unwrap_or(0),
        "modifiedAt": modified.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|duration| duration.as_millis()).unwrap_or(0),
        "isFile": metadata.is_file(),
        "isDirectory": metadata.is_dir()
    }))
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    Command::new("open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn read_clipboard() -> Result<String, String> {
    let output = Command::new("pbpaste")
        .output()
        .map_err(|error| error.to_string())?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[tauri::command]
fn write_clipboard(text: String) -> Result<(), String> {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|error| error.to_string())?;
    }
    child.wait().map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
fn show_message_box(title: String, text: String) -> Result<(), String> {
    let script = format!(
        "display dialog {} buttons {{\"OK\"}} default button \"OK\" with title {}",
        quote_applescript(&text),
        quote_applescript(&title)
    );
    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn quote_applescript(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    )
}

#[tauri::command]
fn show_notification(title: String, message: String) -> Result<(), String> {
    let script = format!(
        "display notification {} with title {}",
        quote_applescript(&message),
        quote_applescript(&title)
    );
    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn show_window<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_platform,
            get_environment_value,
            read_text_file,
            write_text_file,
            exit_app,
            show_window,
            execute_command,
            create_directory,
            read_binary_file,
            write_binary_file,
            get_stats,
            open_url,
            read_clipboard,
            write_clipboard,
            show_message_box,
            show_notification
        ])
        .run(tauri::generate_context!())
        .expect("error while running AppleBlox");
}

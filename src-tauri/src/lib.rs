mod assets;

use assets::AssetServer;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Runtime, State, WindowEvent};

static NEXT_PROCESS_ID: AtomicU32 = AtomicU32::new(1);
static NEXT_WATCHER_ID: AtomicU32 = AtomicU32::new(1);

#[derive(Default)]
struct ProcessRegistry(Mutex<HashMap<u32, ManagedProcess>>);

#[derive(Default)]
struct WatcherRegistry(Mutex<HashMap<u32, RecommendedWatcher>>);

struct ManagedProcess {
    pid: u32,
    stdin: Option<ChildStdin>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SpawnedProcess {
    id: u32,
    pid: u32,
}

#[derive(Clone, serde::Serialize)]
struct SpawnedProcessEvent {
    id: u32,
    action: String,
    data: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
    os: String,
    pid: String,
    port: u16,
    path: String,
    args: Vec<String>,
    arch: String,
    version: String,
    app_id: String,
    app_version: String,
    cwd: String,
    mode: String,
}

#[derive(serde::Serialize)]
struct DirectoryEntry {
    entry: String,
    path: String,
    #[serde(rename = "type")]
    entry_type: String,
}

#[derive(Clone, serde::Serialize)]
struct FileWatchEvent {
    id: u32,
    path: String,
}

#[derive(serde::Serialize)]
struct ExecutionResult {
    std_out: String,
    std_err: String,
    exit_code: i32,
}

#[derive(serde::Serialize)]
struct OsInfo {
    name: String,
    version: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CpuInfo {
    model: String,
    frequency: u64,
    architecture: String,
    logical_threads: usize,
}

#[derive(serde::Serialize)]
struct MemoryStatistics {
    total: u64,
    available: u64,
}

#[derive(serde::Serialize)]
struct MemoryInfo {
    physical: MemoryStatistics,
    #[serde(rename = "virtual")]
    virtual_memory: MemoryStatistics,
}

#[derive(serde::Serialize)]
struct DisplayResolution {
    width: u32,
    height: u32,
}

#[derive(serde::Serialize)]
struct DisplayInfo {
    resolution: DisplayResolution,
    dpi: f64,
}

#[tauri::command]
async fn execute_command(
    command: String,
    args: Vec<String>,
    cwd: Option<String>,
    background: Option<bool>,
) -> Result<ExecutionResult, String> {
    tauri::async_runtime::spawn_blocking(move || run_command(command, args, cwd, background))
        .await
        .map_err(|error| error.to_string())?
}

fn run_command(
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
        process.stdout(Stdio::null()).stderr(Stdio::null());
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
fn spawn_process<R: Runtime>(
    app: AppHandle<R>,
    processes: State<'_, ProcessRegistry>,
    command: String,
    args: Vec<String>,
    cwd: Option<String>,
    envs: Option<HashMap<String, String>>,
) -> Result<SpawnedProcess, String> {
    let mut process = Command::new(command);
    process
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = cwd {
        process.current_dir(cwd);
    }
    if let Some(envs) = envs {
        process.envs(envs);
    }

    let mut child = process.spawn().map_err(|error| error.to_string())?;
    let pid = child.id();
    let id = NEXT_PROCESS_ID.fetch_add(1, Ordering::Relaxed);
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Failed to capture child process stdin".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to capture child process stdout".to_string())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Failed to capture child process stderr".to_string())?;

    processes
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .insert(
            id,
            ManagedProcess {
                pid,
                stdin: Some(stdin),
            },
        );

    forward_process_output(app.clone(), id, "stdOut", stdout);
    forward_process_output(app.clone(), id, "stdErr", stderr);
    monitor_process(app, id, child);

    Ok(SpawnedProcess { id, pid })
}

#[tauri::command]
fn update_spawned_process(
    processes: State<'_, ProcessRegistry>,
    process_id: u32,
    action: String,
    data: Option<String>,
) -> Result<(), String> {
    let mut registry = processes.0.lock().map_err(|error| error.to_string())?;
    let process = registry
        .get_mut(&process_id)
        .ok_or_else(|| format!("Process {process_id} is no longer running"))?;

    match action.as_str() {
        "stdIn" => process
            .stdin
            .as_mut()
            .ok_or_else(|| format!("Process {process_id} stdin is closed"))?
            .write_all(data.unwrap_or_default().as_bytes())
            .map_err(|error| error.to_string()),
        "stdInEnd" => {
            process.stdin.take();
            Ok(())
        }
        "terminate" => {
            let result = unsafe { libc::kill(process.pid as libc::pid_t, libc::SIGTERM) };
            if result == 0 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error().to_string())
            }
        }
        _ => Err(format!("Unsupported process action: {action}")),
    }
}

fn forward_process_output<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    action: &'static str,
    mut stream: impl Read + Send + 'static,
) {
    thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(bytes_read) => {
                    let data = String::from_utf8_lossy(&buffer[..bytes_read]).into_owned();
                    emit_process_event(&app, id, action, data);
                }
                Err(error) => {
                    eprintln!("Failed to read {action} from process {id}: {error}");
                    break;
                }
            }
        }
    });
}

fn monitor_process<R: Runtime>(app: AppHandle<R>, id: u32, mut child: Child) {
    thread::spawn(move || {
        let exit_code = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.code().unwrap_or(-1),
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(error) => {
                    eprintln!("Failed to monitor process {id}: {error}");
                    break -1;
                }
            }
        };

        emit_process_event(&app, id, "exit", exit_code.to_string());
        if let Ok(mut processes) = app.state::<ProcessRegistry>().0.lock() {
            processes.remove(&id);
        }
    });
}

fn emit_process_event<R: Runtime>(app: &AppHandle<R>, id: u32, action: &str, data: String) {
    if let Err(error) = app.emit(
        "spawnedProcess",
        SpawnedProcessEvent {
            id,
            action: action.to_string(),
            data,
        },
    ) {
        eprintln!("Failed to deliver process event for {id}: {error}");
    }
}

#[tauri::command]
fn get_platform() -> String {
    if cfg!(target_os = "macos") {
        "Darwin".to_string()
    } else {
        std::env::consts::OS.to_string()
    }
}

#[tauri::command]
fn get_environment_value(name: String) -> Option<String> {
    std::env::var(name).ok()
}

#[tauri::command]
fn get_app_config() -> serde_json::Value {
    serde_json::json!({
        "applicationId": "ch.origaming.appleblox",
        "version": env!("CARGO_PKG_VERSION")
    })
}

#[tauri::command]
fn get_runtime_info<R: Runtime>(
    app: AppHandle<R>,
    asset_server: State<'_, AssetServer>,
) -> Result<RuntimeInfo, String> {
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let path = if cfg!(debug_assertions) {
        cwd.clone()
    } else {
        app.path()
            .resource_dir()
            .map_err(|error| error.to_string())?
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    };
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();

    Ok(RuntimeInfo {
        os: get_platform(),
        pid: std::process::id().to_string(),
        port: asset_server.port(),
        path: path.to_string_lossy().into_owned(),
        args,
        arch: arch.to_string(),
        version: "Tauri".to_string(),
        app_id: "ch.origaming.appleblox".to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        cwd: cwd.to_string_lossy().into_owned(),
        mode: if cfg!(debug_assertions) {
            "dev".to_string()
        } else {
            "prod".to_string()
        },
    })
}

#[tauri::command]
fn mount_assets(
    asset_server: State<'_, AssetServer>,
    prefix: String,
    path: String,
) -> Result<(), String> {
    asset_server.mount(prefix, path)
}

#[tauri::command]
fn get_system_path<R: Runtime>(app: AppHandle<R>, name: String) -> Result<String, String> {
    let path = match name.as_str() {
        "data" => app
            .path()
            .home_dir()
            .map(|home| home.join("Library/Application Support")),
        "config" => app.path().app_config_dir(),
        "cache" => app.path().app_cache_dir(),
        "downloads" => app.path().download_dir(),
        "home" => app.path().home_dir(),
        _ => return Err(format!("Unsupported system path: {name}")),
    }
    .map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn get_runtime_architecture() -> String {
    match std::env::consts::ARCH {
        "aarch64" => "arm64".to_string(),
        "x86_64" => "x64".to_string(),
        other => other.to_string(),
    }
}

#[tauri::command]
fn get_os_name() -> String {
    sysinfo::System::name().unwrap_or_else(|| std::env::consts::OS.to_string())
}

#[tauri::command]
fn get_os_version() -> String {
    sysinfo::System::os_version().unwrap_or_else(|| "Unknown".to_string())
}

#[tauri::command]
fn get_os_info() -> OsInfo {
    OsInfo {
        name: get_os_name(),
        version: get_os_version(),
    }
}

#[tauri::command]
fn get_cpu_info() -> CpuInfo {
    let system = sysinfo::System::new_all();
    let cpu = system.cpus().first();
    CpuInfo {
        model: cpu.map(|cpu| cpu.brand().to_string()).unwrap_or_default(),
        frequency: cpu.map(|cpu| cpu.frequency()).unwrap_or_default(),
        architecture: get_runtime_architecture(),
        logical_threads: system.cpus().len(),
    }
}

#[tauri::command]
fn get_memory_info() -> MemoryInfo {
    let mut system = sysinfo::System::new_all();
    system.refresh_memory();
    MemoryInfo {
        physical: MemoryStatistics {
            total: system.total_memory(),
            available: system.available_memory(),
        },
        virtual_memory: MemoryStatistics {
            total: system.total_swap(),
            available: system.free_swap(),
        },
    }
}

#[tauri::command]
fn get_displays<R: Runtime>(app: AppHandle<R>) -> Result<Vec<DisplayInfo>, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    let monitors = window
        .available_monitors()
        .map_err(|error| error.to_string())?;
    Ok(monitors
        .into_iter()
        .map(|monitor| {
            let size = monitor.size();
            DisplayInfo {
                resolution: DisplayResolution {
                    width: size.width,
                    height: size.height,
                },
                dpi: monitor.scale_factor() * 96.0,
            }
        })
        .collect())
}

#[tauri::command]
fn read_text_file(path: String, pos: Option<u64>, size: Option<usize>) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    if let Some(position) = pos {
        file.seek(SeekFrom::Start(position))
            .map_err(|error| error.to_string())?;
    }

    let mut bytes = Vec::new();
    if let Some(size) = size {
        file.take(size as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
    } else {
        file.read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
    }
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

#[tauri::command]
fn write_text_file(path: String, contents: String) -> Result<(), String> {
    fs::write(path, contents).map_err(|error| error.to_string())
}

#[tauri::command]
fn append_text_file(path: String, contents: String) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    file.write_all(contents.as_bytes())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn exit_app<R: Runtime>(app: tauri::AppHandle<R>, code: i32) {
    app.exit(code);
}

#[tauri::command]
fn create_directory(path: String) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| error.to_string())
}

#[tauri::command]
fn copy_file(source: String, destination: String) -> Result<(), String> {
    fs::copy(source, destination)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn remove_path(path: String) -> Result<(), String> {
    let path = Path::new(&path);
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if metadata.file_type().is_dir() {
        fs::remove_dir_all(path).map_err(|error| error.to_string())
    } else {
        fs::remove_file(path).map_err(|error| error.to_string())
    }
}

#[tauri::command]
fn read_directory(path: String, recursive: Option<bool>) -> Result<Vec<DirectoryEntry>, String> {
    let root = Path::new(&path);
    let mut entries = Vec::new();
    collect_directory_entries(root, root, recursive.unwrap_or(false), &mut entries)?;
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(entries)
}

fn collect_directory_entries(
    root: &Path,
    current: &Path,
    recursive: bool,
    entries: &mut Vec<DirectoryEntry>,
) -> Result<(), String> {
    for item in fs::read_dir(current).map_err(|error| error.to_string())? {
        let item = item.map_err(|error| error.to_string())?;
        let item_path = item.path();
        let file_type = item.file_type().map_err(|error| error.to_string())?;
        let relative_path = item_path.strip_prefix(root).unwrap_or(&item_path);
        entries.push(DirectoryEntry {
            entry: relative_path.to_string_lossy().into_owned(),
            path: item_path.to_string_lossy().into_owned(),
            entry_type: if file_type.is_dir() {
                "DIRECTORY".to_string()
            } else if file_type.is_file() {
                "FILE".to_string()
            } else {
                "SYMLINK".to_string()
            },
        });

        if recursive && file_type.is_dir() {
            collect_directory_entries(root, &item_path, recursive, entries)?;
        }
    }
    Ok(())
}

#[tauri::command]
fn create_watcher<R: Runtime>(
    app: AppHandle<R>,
    watchers: State<'_, WatcherRegistry>,
    path: String,
) -> Result<u32, String> {
    let id = NEXT_WATCHER_ID.fetch_add(1, Ordering::Relaxed);
    let mut watcher =
        notify::recommended_watcher(move |result: notify::Result<notify::Event>| match result {
            Ok(event) => {
                for changed_path in event.paths {
                    if let Err(error) = app.emit(
                        "watchFile",
                        FileWatchEvent {
                            id,
                            path: changed_path.to_string_lossy().into_owned(),
                        },
                    ) {
                        eprintln!("Failed to deliver filesystem event for watcher {id}: {error}");
                    }
                }
            }
            Err(error) => eprintln!("Filesystem watcher {id} failed: {error}"),
        })
        .map_err(|error| error.to_string())?;
    watcher
        .watch(Path::new(&path), RecursiveMode::Recursive)
        .map_err(|error| error.to_string())?;
    watchers
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .insert(id, watcher);
    Ok(id)
}

#[tauri::command]
fn remove_watcher(watchers: State<'_, WatcherRegistry>, watcher_id: u32) -> Result<(), String> {
    watchers
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&watcher_id)
        .map(|_| ())
        .ok_or_else(|| format!("Filesystem watcher {watcher_id} was not found"))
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
    let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
    let created = metadata.created().ok();
    let modified = metadata.modified().ok();
    Ok(serde_json::json!({
        "createdAt": created.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|duration| duration.as_millis()).unwrap_or(0),
        "modifiedAt": modified.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|duration| duration.as_millis()).unwrap_or(0),
        "isFile": metadata.is_file(),
        "isDirectory": metadata.is_dir()
        ,"size": metadata.len()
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
fn show_window<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(ProcessRegistry::default())
        .manage(WatcherRegistry::default())
        .setup(|app| {
            app.manage(AssetServer::start()?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_platform,
            get_runtime_info,
            mount_assets,
            get_app_config,
            get_system_path,
            get_runtime_architecture,
            get_os_name,
            get_os_version,
            get_os_info,
            get_cpu_info,
            get_memory_info,
            get_displays,
            get_environment_value,
            append_text_file,
            read_text_file,
            write_text_file,
            exit_app,
            show_window,
            execute_command,
            create_directory,
            copy_file,
            remove_path,
            read_directory,
            create_watcher,
            remove_watcher,
            read_binary_file,
            write_binary_file,
            get_stats,
            open_url,
            spawn_process,
            update_spawned_process
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Err(error) = window.emit("windowClose", ()) {
                    eprintln!("Failed to deliver window close event: {error}");
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running AppleBlox");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_directory() -> std::path::PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "appleblox-rust-test-{}-{timestamp}",
            std::process::id()
        ))
    }

    #[test]
    fn command_execution_uses_argument_boundaries() {
        let result = run_command(
            "/usr/bin/printf".to_string(),
            vec!["%s".to_string(), "space;not-a-command".to_string()],
            None,
            None,
        )
        .expect("printf should run");

        assert_eq!(result.std_out, "space;not-a-command");
        assert_eq!(result.exit_code, 0);
    }

    #[test]
    fn filesystem_supports_ranges_append_and_recursive_entries() {
        let root = test_directory();
        fs::create_dir_all(root.join("nested")).expect("test directories should be created");
        let file_path = root.join("nested").join("events.log");
        let file_path_string = file_path.to_string_lossy().into_owned();
        let root_string = root.to_string_lossy().into_owned();

        write_text_file(file_path_string.clone(), "hello".to_string())
            .expect("test file should be written");
        append_text_file(file_path_string.clone(), " world".to_string())
            .expect("test file should be appended");
        assert_eq!(
            read_text_file(file_path_string.clone(), Some(6), Some(5))
                .expect("file range should be read"),
            "world"
        );

        let entries = read_directory(root_string, Some(true))
            .expect("recursive directory entries should be read");
        assert!(entries
            .iter()
            .any(|entry| { entry.entry == "nested/events.log" && entry.entry_type == "FILE" }));

        remove_path(file_path_string).expect("test file should be removed");
        fs::remove_dir_all(root).expect("test directory should be removed");
    }
}

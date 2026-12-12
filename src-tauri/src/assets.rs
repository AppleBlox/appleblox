use percent_encoding::percent_decode_str;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
struct MountTable {
    mounts: Arc<Mutex<HashMap<String, PathBuf>>>,
    port: u16,
}

pub(crate) struct AssetServer {
    port: u16,
    mounts: MountTable,
}

impl AssetServer {
    pub(crate) fn start() -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let port = listener.local_addr()?.port();
        let mounts = MountTable {
            mounts: Arc::new(Mutex::new(HashMap::new())),
            port,
        };
        let server_mounts = mounts.clone();

        thread::spawn(move || {
            for connection in listener.incoming() {
                match connection {
                    Ok(stream) => {
                        let mounts = server_mounts.clone();
                        thread::spawn(move || serve_request(stream, mounts));
                    }
                    Err(error) => eprintln!("Local asset server accept failed: {error}"),
                }
            }
        });

        Ok(Self { port, mounts })
    }

    pub(crate) fn port(&self) -> u16 {
        self.port
    }

    pub(crate) fn mount(&self, prefix: String, path: String) -> Result<(), String> {
        if !prefix.starts_with('/')
            || !prefix.ends_with('/')
            || prefix.contains("..")
            || prefix.contains('?')
            || prefix.contains('#')
        {
            return Err(format!("Invalid asset mount prefix: {prefix}"));
        }

        let root = Path::new(&path)
            .canonicalize()
            .map_err(|error| error.to_string())?;
        if !root.is_dir() {
            return Err(format!(
                "Asset mount path is not a directory: {}",
                root.display()
            ));
        }

        self.mounts
            .mounts
            .lock()
            .map_err(|error| error.to_string())?
            .insert(prefix, root);
        Ok(())
    }
}

fn serve_request(stream: TcpStream, mounts: MountTable) {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if let Err(error) = reader.read_line(&mut request_line) {
        eprintln!("Failed to read local asset request: {error}");
        return;
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let request_path = parts
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default();
    let mut header = String::new();
    let mut origin = None;
    loop {
        header.clear();
        match reader.read_line(&mut header) {
            Ok(0) => break,
            Ok(_) if header == "\r\n" || header == "\n" => break,
            Ok(_) if header.to_ascii_lowercase().starts_with("origin:") => {
                origin = header
                    .split_once(':')
                    .map(|(_, value)| value.trim().to_string());
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("Failed to read local asset request headers: {error}");
                return;
            }
        }
    }

    let stream = reader.into_inner();
    let allowed_origin = origin.filter(|value| is_allowed_origin(value, mounts.port));
    if method != "GET" && method != "HEAD" {
        respond(
            stream,
            "405 Method Not Allowed",
            "text/plain",
            b"Method not allowed",
            method == "HEAD",
            allowed_origin.as_deref(),
        );
        return;
    }

    let decoded_path = percent_decode_str(request_path).decode_utf8_lossy();
    let resolution = resolve_asset(&mounts, &decoded_path);
    match resolution {
        Ok(path) => match std::fs::read(&path) {
            Ok(contents) => {
                let content_type = content_type(&path);
                respond(
                    stream,
                    "200 OK",
                    content_type,
                    &contents,
                    method == "HEAD",
                    allowed_origin.as_deref(),
                );
            }
            Err(error) => {
                eprintln!("Failed to read mounted asset {}: {error}", path.display());
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain",
                    b"Not found",
                    method == "HEAD",
                    allowed_origin.as_deref(),
                );
            }
        },
        Err(status) => {
            let (code, message) = match status {
                AssetResolutionError::Forbidden => ("403 Forbidden", "Forbidden"),
                AssetResolutionError::NotFound => ("404 Not Found", "Not found"),
            };
            respond(
                stream,
                code,
                "text/plain",
                message.as_bytes(),
                method == "HEAD",
                allowed_origin.as_deref(),
            );
        }
    }
}

enum AssetResolutionError {
    Forbidden,
    NotFound,
}

fn is_allowed_origin(origin: &str, port: u16) -> bool {
    matches!(
        origin,
        "tauri://localhost"
            | "http://tauri.localhost"
            | "https://tauri.localhost"
            | "http://localhost:5173"
    ) || origin == format!("http://localhost:{port}")
}

fn resolve_asset(mounts: &MountTable, request_path: &str) -> Result<PathBuf, AssetResolutionError> {
    let mounts = mounts
        .mounts
        .lock()
        .map_err(|_| AssetResolutionError::NotFound)?;
    let (prefix, root) = mounts
        .iter()
        .filter(|(prefix, _)| request_path.starts_with(prefix.as_str()))
        .max_by_key(|(prefix, _)| prefix.len())
        .ok_or(AssetResolutionError::NotFound)?;
    let relative_path = Path::new(&request_path[prefix.len()..]);

    if relative_path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(AssetResolutionError::Forbidden);
    }

    let resolved = root
        .join(relative_path)
        .canonicalize()
        .map_err(|_| AssetResolutionError::NotFound)?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(AssetResolutionError::Forbidden);
    }
    Ok(resolved)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("gif") => "image/gif",
        Some("html") => "text/html; charset=utf-8",
        Some("icns") => "image/icns",
        Some("jpeg" | "jpg") => "image/jpeg",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("ttf") => "font/ttf",
        Some("webp") => "image/webp",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn respond(
    mut stream: TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
    allowed_origin: Option<&str>,
) {
    let cors_headers = allowed_origin
        .map(|origin| format!("Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\n"))
        .unwrap_or_default();
    let response_header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{cors_headers}Connection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        body.len()
    );
    if let Err(error) = stream.write_all(response_header.as_bytes()) {
        eprintln!("Failed to write local asset response headers: {error}");
        return;
    }
    if !head_only {
        if let Err(error) = stream.write_all(body) {
            eprintln!("Failed to write local asset response body: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn serves_mounted_files_and_rejects_traversal() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "appleblox-asset-test-{}-{timestamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("temporary asset directory should be created");
        std::fs::write(root.join("preview.txt"), "preview").expect("test asset should be written");

        let server = AssetServer::start().expect("local asset server should start");
        server
            .mount(
                "/previews/".to_string(),
                root.to_string_lossy().into_owned(),
            )
            .expect("asset mount should register");

        let get = |path: &str, origin: Option<&str>| {
            let mut stream = TcpStream::connect(("127.0.0.1", server.port()))
                .expect("local asset server should accept connections");
            write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\n")
                .expect("request should be sent");
            if let Some(origin) = origin {
                write!(stream, "Origin: {origin}\r\n").expect("origin should be sent");
            }
            write!(stream, "\r\n").expect("request should be terminated");
            let mut response = String::new();
            stream
                .read_to_string(&mut response)
                .expect("response should be read");
            response
        };

        let asset_response = get("/previews/preview.txt", Some("tauri://localhost"));
        assert!(asset_response.starts_with("HTTP/1.1 200 OK"));
        assert!(asset_response.ends_with("preview"));
        assert!(asset_response.contains("Access-Control-Allow-Origin: tauri://localhost"));

        let untrusted_origin = get("/previews/preview.txt", Some("https://example.invalid"));
        assert!(!untrusted_origin.contains("Access-Control-Allow-Origin"));

        let traversal_response = get("/previews/%2e%2e/secret.txt", None);
        assert!(traversal_response.starts_with("HTTP/1.1 403 Forbidden"));

        std::fs::remove_dir_all(&root).expect("temporary asset directory should be removed");
    }
}

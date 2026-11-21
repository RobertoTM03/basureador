#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tao::event::{Event, WindowEvent};
use tao::dpi::PhysicalSize;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{IconExtWindows, WindowExtWindows};
use tao::window::{Icon, Theme, WindowBuilder};
use wry::http::{header, Request, Response};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

const INDEX_HTML: &str = include_str!("../assets/index.html");
const VIEWER_3D: &str = include_str!("../assets/viewer3d.js");
const VIEWER_DOCS: &str = include_str!("../assets/docview.js");
const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

// ───────────────────────── Estado ─────────────────────────

#[derive(Clone, Serialize, Deserialize, Default)]
struct Config {
    source: String,
    dest: Option<String>,
    trash: Option<String>,
    keep_structure: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct Persist {
    last: Option<Config>,
    /// Atajos de teclado personalizados (JSON libre definido por la interfaz).
    keys: Option<Value>,
    /// Archivos "conservados" que se quedan en su sitio, por carpeta origen.
    kept: HashMap<String, HashSet<String>>,
}

enum Undo {
    Moved { from: PathBuf, to: PathBuf },
    Trashed { from: PathBuf },
    Kept { path: PathBuf },
}

struct App {
    cfg: Mutex<Option<Config>>,
    persist: Mutex<Persist>,
    undo: Mutex<Vec<Undo>>,
    /// Vigilante de la carpeta que se está viendo (cambios hechos desde fuera de la app).
    watcher: Mutex<Option<RecommendedWatcher>>,
    /// Cada evento del sistema de archivos relevante manda un aviso aquí; un hilo los agrupa.
    changes: mpsc::Sender<()>,
}

fn state_file() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("basureador").join("state.json")
}

impl App {
    fn load(changes: mpsc::Sender<()>) -> Self {
        let persist = fs::read_to_string(state_file())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        App {
            cfg: Mutex::new(None),
            persist: Mutex::new(persist),
            undo: Mutex::new(vec![]),
            watcher: Mutex::new(None),
            changes,
        }
    }
    /// Vigila `dir` (y lo que cuelga hasta dos niveles: sus elementos y el recuento de las subcarpetas).
    /// Devuelve false si el sistema no deja vigilarla; la interfaz entonces consulta cada pocos segundos.
    fn watch(&self, dir: &Path) -> bool {
        let mut slot = self.watcher.lock().unwrap();
        *slot = None; // suelta la anterior primero (un vigilante abierto bloquea renombrar su carpeta)
        if dir.as_os_str().is_empty() {
            return false;
        }
        let tx = self.changes.clone();
        let base = dir.to_path_buf();
        let made = notify::recommended_watcher(move |ev: notify::Result<notify::Event>| {
            let near = match ev {
                // Error o desbordamiento del búfer del sistema: mejor reconsultar por si acaso.
                Err(_) => true,
                Ok(e) if matches!(e.kind, notify::EventKind::Access(_)) => false,
                Ok(e) => {
                    e.paths.is_empty()
                        || e.paths.iter().any(|p| p.strip_prefix(&base).map(|r| r.components().count() <= 2).unwrap_or(true))
                }
            };
            if near {
                let _ = tx.send(());
            }
        })
        .and_then(|mut w| w.watch(dir, RecursiveMode::Recursive).map(|_| w));
        match made {
            Ok(w) => {
                *slot = Some(w);
                true
            }
            Err(_) => false,
        }
    }
    fn save(&self) {
        let p = state_file();
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string(&*self.persist.lock().unwrap()) {
            let _ = fs::write(p, s);
        }
    }
    fn config(&self) -> Result<Config, String> {
        self.cfg.lock().unwrap().clone().ok_or_else(|| "Sesión no iniciada".to_string())
    }
}

// ───────────────────────── Utilidades de archivos ─────────────────────────

const FORMATS: &[(&str, &[&str])] = &[
    ("image", &["jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "avif", "ico", "jfif"]),
    ("video", &["mp4", "webm", "mkv", "mov", "m4v", "avi", "ogv", "wmv", "flv", "mpg", "mpeg", "3gp"]),
    ("audio", &["mp3", "wav", "ogg", "flac", "m4a", "aac", "opus", "wma"]),
    ("pdf", &["pdf"]),
    ("model", &["glb", "gltf", "obj", "stl", "ply", "fbx"]),
    ("doc", &["docx"]),
    ("sheet", &["xlsx", "xlsm", "xls", "ods"]),
    ("text", &["txt", "md", "log", "json", "xml", "csv", "tsv", "yaml", "yml", "toml", "ini", "cfg", "rs", "py", "js", "tsx", "jsx", "html", "htm", "css", "c", "h", "cpp", "hpp", "java", "cs", "go", "sh", "bat", "ps1", "sql", "srt", "lrc", "gitignore", "env"]),
];

fn kind_of(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return "dir";
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    FORMATS.iter().find(|(_, exts)| exts.contains(&ext.as_str())).map(|(k, _)| *k).unwrap_or("other")
}

/// Archivos que Windows crea solos en las carpetas: no cuentan como contenido ni se listan.
fn is_system_noise(name: &str) -> bool {
    let n = name.to_lowercase();
    n == "desktop.ini" || n == "thumbs.db"
}

/// Elementos que contiene una carpeta, sin contar el ruido del sistema.
fn count_entries(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|r| r.flatten().filter(|e| !is_system_noise(&e.file_name().to_string_lossy())).count())
        .unwrap_or(0)
}

fn same_path(a: &str, b: &str) -> bool {
    let n = |s: &str| s.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    n(a) == n(b)
}

fn unique_target(target: PathBuf) -> PathBuf {
    if !target.exists() {
        return target;
    }
    let stem = target.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = target.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let parent = target.parent().map(Path::to_path_buf).unwrap_or_default();
    (1..)
        .map(|i| parent.join(format!("{stem} ({i}){ext}")))
        .find(|p| !p.exists())
        .unwrap()
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &t)?;
        } else {
            fs::copy(e.path(), t)?;
        }
    }
    Ok(())
}

fn move_path(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear {}: {e}", parent.display()))?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Probablemente otra unidad: copiar y borrar.
    if from.is_dir() {
        copy_dir(from, to).map_err(|e| format!("Error copiando carpeta: {e}"))?;
        fs::remove_dir_all(from).map_err(|e| format!("Copiada, pero no se pudo borrar el original: {e}"))
    } else {
        fs::copy(from, to).map_err(|e| format!("Error copiando: {e}"))?;
        fs::remove_file(from).map_err(|e| format!("Copiado, pero no se pudo borrar el original: {e}"))
    }
}

fn target_in(cfg: &Config, file: &Path, base: &str) -> PathBuf {
    let base = PathBuf::from(base);
    let rel = if cfg.keep_structure {
        file.strip_prefix(&cfg.source).ok().map(Path::to_path_buf)
    } else {
        None
    };
    let rel = rel.unwrap_or_else(|| PathBuf::from(file.file_name().unwrap_or_default()));
    unique_target(base.join(rel))
}

// ───────────────────────── API ─────────────────────────

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn api(app: &App, cmd: &str, a: Value) -> Result<Value, String> {
    match cmd {
        "init" => {
            let p = app.persist.lock().unwrap();
            Ok(json!({ "last": p.last, "keys": p.keys }))
        }
        "about" => {
            let formats: serde_json::Map<String, Value> =
                FORMATS.iter().map(|(k, e)| (k.to_string(), json!(e))).collect();
            Ok(json!({
                "version": env!("CARGO_PKG_VERSION"),
                "formats": formats,
                "state_file": state_file().to_string_lossy(),
            }))
        }
        "watch" => Ok(json!({ "ok": app.watch(Path::new(&s(&a, "path"))) })),
        "set_keys" => {
            app.persist.lock().unwrap().keys = a.get("keys").cloned();
            app.save();
            Ok(json!({}))
        }
        "pick_folder" => {
            let mut d = rfd::FileDialog::new().set_title(s(&a, "title"));
            let start = s(&a, "start");
            if !start.is_empty() && Path::new(&start).is_dir() {
                d = d.set_directory(start);
            }
            Ok(json!({ "path": d.pick_folder().map(|p| p.to_string_lossy().to_string()) }))
        }
        "start" => {
            let opt = |k: &str| Some(s(&a, k)).filter(|x| !x.is_empty());
            let cfg = Config {
                source: s(&a, "source"),
                dest: opt("dest"),
                trash: opt("trash"),
                keep_structure: a.get("keep_structure").and_then(Value::as_bool).unwrap_or(true),
            };
            if !Path::new(&cfg.source).is_dir() {
                return Err("La carpeta a explorar no existe.".into());
            }
            if let Some(d) = &cfg.dest {
                if same_path(d, &cfg.source) {
                    return Err("La carpeta de destino no puede ser la misma que la explorada.".into());
                }
                fs::create_dir_all(d).map_err(|e| format!("No se pudo crear el destino: {e}"))?;
            }
            if let Some(t) = &cfg.trash {
                if same_path(t, &cfg.source) {
                    return Err("La carpeta de eliminación no puede ser la misma que la explorada.".into());
                }
                if cfg.dest.as_deref().is_some_and(|d| same_path(d, t)) {
                    return Err("Destino y eliminación no pueden ser la misma carpeta.".into());
                }
                fs::create_dir_all(t).map_err(|e| format!("No se pudo crear la carpeta de eliminación: {e}"))?;
            }
            app.persist.lock().unwrap().last = Some(cfg.clone());
            app.save();
            app.undo.lock().unwrap().clear();
            *app.cfg.lock().unwrap() = Some(cfg);
            Ok(json!({}))
        }
        "reset_marks" => {
            let n = app.persist.lock().unwrap().kept.remove(&s(&a, "source")).map(|k| k.len()).unwrap_or(0);
            app.save();
            Ok(json!({ "count": n }))
        }
        "list" => {
            let cfg = app.config()?;
            let dir = PathBuf::from(s(&a, "path"));
            let kept = app.persist.lock().unwrap().kept.get(&cfg.source).cloned().unwrap_or_default();
            let mut out = vec![];
            for e in fs::read_dir(&dir).map_err(|e| format!("No se pudo leer la carpeta: {e}"))?.flatten() {
                let p = e.path();
                let ps = p.to_string_lossy().to_string();
                if cfg.dest.as_deref().is_some_and(|d| same_path(d, &ps))
                    || cfg.trash.as_deref().is_some_and(|d| same_path(d, &ps))
                {
                    continue;
                }
                let name = e.file_name().to_string_lossy().to_string();
                if is_system_noise(&name) {
                    continue;
                }
                let md = match fs::metadata(&p).or_else(|_| fs::symlink_metadata(&p)) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                let is_dir = md.is_dir();
                let count = if is_dir { count_entries(&p) } else { 0 };
                let modified = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                out.push(json!({
                    "name": name,
                    "path": ps,
                    "is_dir": is_dir,
                    "size": if is_dir { 0 } else { md.len() },
                    "modified": modified,
                    "kind": kind_of(&p, is_dir),
                    "count": count,
                    "kept": kept.contains(&ps),
                }));
            }
            Ok(json!({ "entries": out }))
        }
        "decide" => {
            let cfg = app.config()?;
            let path = PathBuf::from(s(&a, "path"));
            let ps = path.to_string_lossy().to_string();
            if !path.exists() {
                return Err("El elemento ya no existe.".into());
            }
            match s(&a, "action").as_str() {
                "keep" => {
                    if let Some(d) = &cfg.dest {
                        let to = target_in(&cfg, &path, d);
                        move_path(&path, &to)?;
                        app.undo.lock().unwrap().push(Undo::Moved { from: path, to: to.clone() });
                        Ok(json!({ "removed": true, "msg": format!("Conservado → {}", to.display()) }))
                    } else {
                        app.persist.lock().unwrap().kept.entry(cfg.source.clone()).or_default().insert(ps);
                        app.save();
                        app.undo.lock().unwrap().push(Undo::Kept { path });
                        Ok(json!({ "removed": false, "msg": "Conservado (marcado como procesado)" }))
                    }
                }
                "discard" => {
                    if let Some(t) = &cfg.trash {
                        let to = target_in(&cfg, &path, t);
                        move_path(&path, &to)?;
                        app.undo.lock().unwrap().push(Undo::Moved { from: path, to: to.clone() });
                        Ok(json!({ "removed": true, "msg": format!("Descartado → {}", to.display()) }))
                    } else {
                        trash::delete(&path).map_err(|e| format!("No se pudo enviar a la papelera: {e}"))?;
                        app.undo.lock().unwrap().push(Undo::Trashed { from: path });
                        Ok(json!({ "removed": true, "msg": "Enviado a la papelera" }))
                    }
                }
                _ => Err("Acción desconocida".into()),
            }
        }
        "undo" => {
            let cfg = app.config()?;
            let last = app.undo.lock().unwrap().pop().ok_or("No hay nada que deshacer.")?;
            match last {
                Undo::Moved { from, to } => {
                    let dest = unique_target(from.clone());
                    move_path(&to, &dest)?;
                    Ok(json!({ "path": dest.to_string_lossy(), "msg": "Acción deshecha" }))
                }
                Undo::Kept { path } => {
                    app.persist.lock().unwrap().kept.entry(cfg.source).or_default().remove(&*path.to_string_lossy());
                    app.save();
                    Ok(json!({ "path": path.to_string_lossy(), "msg": "Marca eliminada" }))
                }
                Undo::Trashed { from } => {
                    let want = from.to_string_lossy().to_string();
                    let mut items: Vec<_> = trash::os_limited::list()
                        .map_err(|e| format!("No se pudo leer la papelera: {e}"))?
                        .into_iter()
                        .filter(|i| same_path(&i.original_path().to_string_lossy(), &want))
                        .collect();
                    items.sort_by_key(|i| i.time_deleted);
                    let item = items.pop().ok_or("No se encontró el elemento en la papelera.")?;
                    trash::os_limited::restore_all([item])
                        .map_err(|e| format!("No se pudo restaurar: {e}"))?;
                    Ok(json!({ "path": want, "msg": "Restaurado desde la papelera" }))
                }
            }
        }
        "open" => {
            open::that(s(&a, "path")).map_err(|e| e.to_string())?;
            Ok(json!({}))
        }
        "reveal" => {
            let p = s(&a, "path");
            if !Path::new(&p).exists() {
                return Err("El elemento ya no existe.".into());
            }
            // `raw_arg`: Explorer no entiende el entrecomillado que `arg` aplica al argumento entero
            // (`"/select,C: b"`) y abría "Documentos" sin seleccionar nada.
            std::process::Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", p.replace('/', "\\")))
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(json!({}))
        }
        // Portapapeles: archivo o carpeta (CF_HDROP, se pega en el Explorador y en otras apps) y texto.
        "copy_file" => {
            let p = s(&a, "path").replace('/', "\\");
            if !Path::new(&p).exists() {
                return Err("El elemento ya no existe.".into());
            }
            let _clip = clipboard_win::Clipboard::new_attempts(10)
                .map_err(|e| format!("No se pudo abrir el portapapeles: {e}"))?;
            clipboard_win::raw::set_file_list_with(&[p.as_str()], clipboard_win::options::DoClear)
                .map_err(|e| format!("No se pudo copiar al portapapeles: {e}"))?;
            Ok(json!({}))
        }
        "copy_text" => {
            clipboard_win::set_clipboard_string(&s(&a, "text"))
                .map_err(|e| format!("No se pudo copiar al portapapeles: {e}"))?;
            Ok(json!({}))
        }
        "read_text" => {
            let mut f = fs::File::open(s(&a, "path")).map_err(|e| e.to_string())?;
            let mut buf = vec![0u8; 256 * 1024];
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            buf.truncate(n);
            let truncated = f.metadata().map(|m| m.len() as usize > n).unwrap_or(false);
            Ok(json!({ "text": String::from_utf8_lossy(&buf), "truncated": truncated }))
        }
        _ => Err(format!("Comando desconocido: {cmd}")),
    }
}

// ───────────────────────── Servidor del protocolo "app" ─────────────────────────

fn text_resp(status: u16, mime: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .unwrap()
}

fn serve_file(req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let query = req.uri().query().unwrap_or("");
    let raw = query.split('&').find_map(|kv| kv.strip_prefix("p=")).unwrap_or("");
    let path = PathBuf::from(percent_decode_str(raw).decode_utf8_lossy().to_string());
    let Ok(mut f) = fs::File::open(&path) else {
        return text_resp(404, "text/plain", b"not found".to_vec());
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mime = mime_guess::from_path(&path).first_or_octet_stream().to_string();

    // Soporte de Range para poder avanzar/retroceder en vídeo y audio.
    let range = req
        .headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("bytes="))
        .and_then(|v| {
            let (a, b) = v.split_once('-')?;
            let start: u64 = a.parse().ok()?;
            let end: Option<u64> = b.parse().ok();
            Some((start, end))
        });

    let (status, start, end) = match range {
        Some((start, end)) if len > 0 && start < len => {
            let cap = start + 8 * 1024 * 1024 - 1;
            (206, start, end.unwrap_or(len - 1).min(len - 1).min(cap))
        }
        Some(_) => {
            return Response::builder()
                .status(416)
                .header(header::CONTENT_RANGE, format!("bytes */{len}"))
                .body(vec![])
                .unwrap();
        }
        None => (200, 0, len.saturating_sub(1)),
    };
    let mut buf = vec![0u8; if len == 0 { 0 } else { (end - start + 1) as usize }];
    if f.seek(SeekFrom::Start(start)).is_err() || f.read_exact(&mut buf).is_err() {
        return text_resp(500, "text/plain", b"read error".to_vec());
    }
    let mut b = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "no-store");
    if status == 206 {
        b = b.header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"));
    }
    b.body(buf).unwrap()
}

fn handle(app: &App, req: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = req.uri().path().to_string();
    if path == "/" {
        return text_resp(200, "text/html; charset=utf-8", INDEX_HTML.as_bytes().to_vec());
    }
    if path == "/logo.png" {
        return text_resp(200, "image/png", LOGO_PNG.to_vec());
    }
    if path == "/viewer3d.js" {
        return text_resp(200, "text/javascript; charset=utf-8", VIEWER_3D.as_bytes().to_vec());
    }
    if path == "/docview.js" {
        return text_resp(200, "text/javascript; charset=utf-8", VIEWER_DOCS.as_bytes().to_vec());
    }
    if path == "/file" {
        return serve_file(&req);
    }
    if let Some(cmd) = path.strip_prefix("/api/") {
        let args: Value = serde_json::from_slice(req.body()).unwrap_or(Value::Null);
        let out = match api(app, cmd, args) {
            Ok(v) => v,
            Err(e) => json!({ "error": e }),
        };
        return text_resp(200, "application/json", out.to_string().into_bytes());
    }
    text_resp(404, "text/plain", b"not found".to_vec())
}

fn main() -> wry::Result<()> {
    let (tx, rx) = mpsc::channel::<()>();
    let app = Arc::new(App::load(tx));
    let event_loop = EventLoopBuilder::<()>::with_user_event().build();

    // Agrupa las ráfagas de eventos (una copia o descarga genera cientos): avisa a la ventana cuando
    // pasan 300 ms sin novedades, o como mucho cada 2 s si los cambios no paran.
    let proxy = event_loop.create_proxy();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            let start = Instant::now();
            loop {
                let left = Duration::from_secs(2).saturating_sub(start.elapsed()).min(Duration::from_millis(300));
                if left.is_zero() {
                    break;
                }
                match rx.recv_timeout(left) {
                    Ok(()) => {}
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            if proxy.send_event(()).is_err() {
                return;
            }
        }
    });

    let window = WindowBuilder::new()
        .with_title("Basureador")
        .with_theme(Some(Theme::Dark))
        .with_inner_size(tao::dpi::LogicalSize::new(1320.0, 820.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(900.0, 600.0))
        .build(&event_loop)
        .expect("no se pudo crear la ventana");

    // Icono de la ventana (barra de título) y de la barra de tareas / Alt+Tab, tomado del recurso incrustado
    // por build.rs, en el tamaño que corresponde a la escala de pantalla (los .ico traen 16…256 px).
    let sf = window.scale_factor();
    let px = |n: f64| {
        let v = (n * sf).round() as u32;
        PhysicalSize::new(v, v)
    };
    if let Ok(i) = Icon::from_resource(1, Some(px(16.0))) {
        window.set_window_icon(Some(i));
    }
    if let Ok(i) = Icon::from_resource(1, Some(px(32.0))) {
        window.set_taskbar_icon(Some(i));
    }

    let data_dir = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("basureador").join("webview");
    let mut ctx = WebContext::new(Some(data_dir));

    let app2 = app.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_browser_accelerator_keys(false)
        .with_background_color((30, 30, 30, 255))
        .with_asynchronous_custom_protocol("app".into(), move |_id, req, responder| {
            let app = app2.clone();
            std::thread::spawn(move || responder.respond(handle(&app, req)));
        })
        .with_url("http://app.localhost/")
        .build(&window)?;

    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            // La carpeta vigilada ha cambiado fuera de la app: la interfaz decide qué hacer.
            Event::UserEvent(()) => {
                let _ = webview.evaluate_script("window.__fsChanged&&window.__fsChanged()");
            }
            _ => {}
        }
    });
}

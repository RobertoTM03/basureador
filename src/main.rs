#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{HashMap, HashSet};
use std::collections::hash_map::{DefaultHasher, RandomState};
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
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
use wry::{NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

const INDEX_HTML: &str = include_str!("../assets/index.html");
const I18N_JS: &str = include_str!("../assets/i18n.js");
const VIEWER_3D: &str = include_str!("../assets/viewer3d.js");
const VIEWER_DOCS: &str = include_str!("../assets/docview.js");
const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
/// Licencia propia y avisos de las bibliotecas incluidas: deben acompañar al .exe allá donde vaya.
const LICENSE: &str = include_str!("../LICENSE");
const THIRD_PARTY: &str = include_str!("../THIRD_PARTY_LICENSES.txt");

// ───────────────────────── Idioma ─────────────────────────

/// Idioma de los mensajes; lo fija la interfaz al arrancar (`set_lang`).
static ENGLISH: AtomicBool = AtomicBool::new(false);

fn tr(es: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.load(Ordering::Relaxed) { en } else { es }
}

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
    /// Acciones por lotes (carpetas vacías, duplicados): se deshacen de una vez.
    MovedMany(Vec<(PathBuf, PathBuf)>),
    TrashedMany(Vec<PathBuf>),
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
        self.cfg.lock().unwrap().clone().ok_or_else(|| tr("Sesión no iniciada", "Session not started").to_string())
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

/// Metadatos de un elemento si se puede listar y tratar; `None` si hay que ocultarlo:
/// - los enlaces ocultos del sistema (en Documentos, «Mi música», «Mis imágenes» y «Mis vídeos»,
///   que Explorer no enseña), y
/// - los enlaces cuyo destino no existe o no es accesible. Antes salían como archivos de 0 bytes
///   y al descartarlos decían «ya no existe», porque no hay nada que abrir ni mover.
fn listable_metadata(p: &Path) -> Option<fs::Metadata> {
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    const REPARSE_POINT: u32 = 0x400;
    let attrs = fs::symlink_metadata(p).ok()?.file_attributes();
    if attrs & REPARSE_POINT != 0 && attrs & (HIDDEN | SYSTEM) == (HIDDEN | SYSTEM) {
        return None;
    }
    fs::metadata(p).ok()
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
        fs::create_dir_all(parent).map_err(|e| format!("{} {}: {e}", tr("No se pudo crear", "Could not create"), parent.display()))?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Probablemente otra unidad: copiar y borrar.
    if from.is_dir() {
        copy_dir(from, to).map_err(|e| format!("{}: {e}", tr("Error copiando carpeta", "Error copying folder")))?;
        fs::remove_dir_all(from).map_err(|e| format!("{}: {e}", tr("Copiada, pero no se pudo borrar el original", "Copied, but the original could not be deleted")))
    } else {
        fs::copy(from, to).map_err(|e| format!("{}: {e}", tr("Error copiando", "Error copying")))?;
        fs::remove_file(from).map_err(|e| format!("{}: {e}", tr("Copiado, pero no se pudo borrar el original", "Copied, but the original could not be deleted")))
    }
}

/// Restaura de la papelera los elementos que se enviaron desde esas rutas (el más reciente de cada una).
fn restore_from_trash(paths: &[PathBuf]) -> Result<usize, String> {
    let mut all: Vec<Option<trash::TrashItem>> = trash::os_limited::list()
        .map_err(|e| format!("{}: {e}", tr("No se pudo leer la papelera", "Could not read the Recycle Bin")))?
        .into_iter()
        .map(Some)
        .collect();
    let mut picks = vec![];
    for want in paths {
        let w = want.to_string_lossy();
        let best = (0..all.len())
            .filter(|&i| all[i].as_ref().is_some_and(|it| same_path(&it.original_path().to_string_lossy(), &w)))
            .max_by_key(|&i| all[i].as_ref().map(|it| it.time_deleted).unwrap_or(0));
        if let Some(i) = best {
            picks.extend(all[i].take());
        }
    }
    if picks.is_empty() {
        return Err(tr("No se encontró el elemento en la papelera.", "The item was not found in the Recycle Bin.").into());
    }
    let n = picks.len();
    trash::os_limited::restore_all(picks).map_err(|e| format!("{}: {e}", tr("No se pudo restaurar", "Could not restore")))?;
    Ok(n)
}

/// ¿Es `p` la carpeta de destino o la de eliminación? Esas nunca se tocan en las búsquedas.
fn is_excluded(cfg: &Config, p: &Path) -> bool {
    let ps = p.to_string_lossy();
    cfg.dest.as_deref().is_some_and(|d| same_path(d, &ps)) || cfg.trash.as_deref().is_some_and(|d| same_path(d, &ps))
}

/// ¿Está `p` dentro de la carpeta explorada? Las acciones por lotes no aceptan rutas de fuera.
fn within_source(cfg: &Config, p: &Path) -> bool {
    let n = |s: &str| s.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let (src, p) = (n(&cfg.source), n(&p.to_string_lossy()));
    p.len() > src.len() && p.starts_with(&src) && p.as_bytes()[src.len()] == b'\\'
}

/// Recorre `dir`: (¿está vacía del todo?, carpetas vacías más externas que cuelgan de ella).
/// Una carpeta que solo tiene carpetas vacías y archivos del sistema cuenta como vacía.
/// Las carpetas ilegibles, los enlaces y el destino/eliminación cuentan como contenido.
fn scan_empty(dir: &Path, cfg: &Config) -> (bool, Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return (false, vec![]) };
    let (mut empty, mut tops) = (true, vec![]);
    for e in rd.flatten() {
        if is_system_noise(&e.file_name().to_string_lossy()) {
            continue;
        }
        let p = e.path();
        match e.file_type() {
            Ok(ft) if ft.is_dir() && !ft.is_symlink() && !is_excluded(cfg, &p) => {
                let (sub_empty, sub_tops) = scan_empty(&p, cfg);
                if sub_empty {
                    tops.push(p);
                } else {
                    empty = false;
                    tops.extend(sub_tops);
                }
            }
            _ => empty = false,
        }
    }
    (empty, tops)
}

struct FileInfo {
    path: PathBuf,
    size: u64,
    modified: u64,
}

fn collect_files(dir: &Path, cfg: &Config, recursive: bool, out: &mut Vec<FileInfo>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        if is_system_noise(&e.file_name().to_string_lossy()) {
            continue;
        }
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if recursive && !is_excluded(cfg, &p) {
                collect_files(&p, cfg, recursive, out);
            }
        } else if let Ok(md) = e.metadata() {
            if md.len() > 0 {
                let modified = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                out.push(FileInfo { path: p, size: md.len(), modified });
            }
        }
    }
}

/// Hash de los primeros `limit` bytes (o de todo el archivo si no hay límite).
fn hash_file(path: &Path, limit: Option<u64>) -> Option<u64> {
    let mut f = fs::File::open(path).ok()?;
    let mut h = DefaultHasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut left = limit.unwrap_or(u64::MAX);
    while left > 0 {
        let want = buf.len().min(left.min(usize::MAX as u64) as usize);
        let n = f.read(&mut buf[..want]).ok()?;
        if n == 0 {
            break;
        }
        h.write(&buf[..n]);
        left -= n as u64;
    }
    Some(h.finish())
}

/// Comparación byte a byte: el hash solo propone candidatos, nunca decide qué se borra.
fn same_content(a: &Path, b: &Path) -> bool {
    let (Ok(mut fa), Ok(mut fb)) = (fs::File::open(a), fs::File::open(b)) else { return false };
    let (mut ba, mut bb) = (vec![0u8; 256 * 1024], vec![0u8; 256 * 1024]);
    loop {
        let Ok(na) = fa.read(&mut ba) else { return false };
        if na == 0 {
            return fb.read(&mut bb).map(|n| n == 0).unwrap_or(false);
        }
        if fb.read_exact(&mut bb[..na]).is_err() || ba[..na] != bb[..na] {
            return false;
        }
    }
}

/// Nombres típicos de una copia: «foto (1).jpg», «foto - Copia.jpg», «Copia de foto.jpg»...
fn looks_like_copy(path: &Path) -> bool {
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let numbered = stem
        .strip_suffix(')')
        .and_then(|r| r.rsplit_once(" ("))
        .is_some_and(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    numbered || stem.contains("- copia") || stem.contains("- copy") || stem.starts_with("copia de ") || stem.starts_with("copy of ")
}

/// Grupos de archivos con el mismo contenido. El primero de cada grupo es el original sugerido:
/// el que no parece una copia y, entre iguales, el más antiguo.
fn find_duplicates(dir: &Path, cfg: &Config, recursive: bool) -> (usize, Vec<Vec<FileInfo>>) {
    let mut files = vec![];
    collect_files(dir, cfg, recursive, &mut files);
    let scanned = files.len();
    let mut by_size: HashMap<u64, Vec<FileInfo>> = HashMap::new();
    for f in files {
        by_size.entry(f.size).or_default().push(f);
    }
    let mut groups = vec![];
    for (_, same_size) in by_size.into_iter().filter(|(_, v)| v.len() > 1) {
        // Primero un hash barato (los primeros 64 KB) y después el completo, solo entre los que coinciden.
        let mut by_head: HashMap<u64, Vec<FileInfo>> = HashMap::new();
        for f in same_size {
            if let Some(h) = hash_file(&f.path, Some(64 * 1024)) {
                by_head.entry(h).or_default().push(f);
            }
        }
        for (_, heads) in by_head.into_iter().filter(|(_, v)| v.len() > 1) {
            let mut by_full: HashMap<u64, Vec<FileInfo>> = HashMap::new();
            for f in heads {
                if let Some(h) = hash_file(&f.path, None) {
                    by_full.entry(h).or_default().push(f);
                }
            }
            for (_, mut cands) in by_full.into_iter().filter(|(_, v)| v.len() > 1) {
                let mut group = vec![cands.remove(0)];
                for c in cands {
                    if same_content(&group[0].path, &c.path) {
                        group.push(c);
                    }
                }
                if group.len() > 1 {
                    group.sort_by(|a, b| {
                        looks_like_copy(&a.path)
                            .cmp(&looks_like_copy(&b.path))
                            .then(a.modified.cmp(&b.modified))
                            .then(a.path.as_os_str().len().cmp(&b.path.as_os_str().len()))
                            .then(a.path.cmp(&b.path))
                    });
                    groups.push(group);
                }
            }
        }
    }
    // Los grupos que más espacio liberan, primero.
    groups.sort_by_key(|g| std::cmp::Reverse(g[0].size * (g.len() as u64 - 1)));
    (scanned, groups)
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
        "set_lang" => {
            ENGLISH.store(s(&a, "lang") != "es", Ordering::Relaxed);
            Ok(json!({}))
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
                return Err(tr("La carpeta a explorar no existe.", "The folder to review does not exist.").into());
            }
            if let Some(d) = &cfg.dest {
                if same_path(d, &cfg.source) {
                    return Err(tr("La carpeta de destino no puede ser la misma que la explorada.", "The destination folder cannot be the folder being reviewed.").into());
                }
                fs::create_dir_all(d).map_err(|e| format!("{}: {e}", tr("No se pudo crear el destino", "Could not create the destination")))?;
            }
            if let Some(t) = &cfg.trash {
                if same_path(t, &cfg.source) {
                    return Err(tr("La carpeta de eliminación no puede ser la misma que la explorada.", "The discard folder cannot be the folder being reviewed.").into());
                }
                if cfg.dest.as_deref().is_some_and(|d| same_path(d, t)) {
                    return Err(tr("Destino y eliminación no pueden ser la misma carpeta.", "Destination and discard cannot be the same folder.").into());
                }
                fs::create_dir_all(t).map_err(|e| format!("{}: {e}", tr("No se pudo crear la carpeta de eliminación", "Could not create the discard folder")))?;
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
            for e in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", tr("No se pudo leer la carpeta", "Could not read the folder")))?.flatten() {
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
                let Some(md) = listable_metadata(&p) else { continue };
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
                return Err(tr("El elemento ya no existe.", "The item no longer exists.").into());
            }
            match s(&a, "action").as_str() {
                "keep" => {
                    if let Some(d) = &cfg.dest {
                        let to = target_in(&cfg, &path, d);
                        move_path(&path, &to)?;
                        app.undo.lock().unwrap().push(Undo::Moved { from: path, to: to.clone() });
                        Ok(json!({ "removed": true, "msg": format!("{} → {}", tr("Conservado", "Kept"), to.display()) }))
                    } else {
                        app.persist.lock().unwrap().kept.entry(cfg.source.clone()).or_default().insert(ps);
                        app.save();
                        app.undo.lock().unwrap().push(Undo::Kept { path });
                        Ok(json!({ "removed": false, "msg": tr("Conservado (marcado como procesado)", "Kept (marked as processed)") }))
                    }
                }
                "discard" => {
                    if let Some(t) = &cfg.trash {
                        let to = target_in(&cfg, &path, t);
                        move_path(&path, &to)?;
                        app.undo.lock().unwrap().push(Undo::Moved { from: path, to: to.clone() });
                        Ok(json!({ "removed": true, "msg": format!("{} → {}", tr("Descartado", "Discarded"), to.display()) }))
                    } else {
                        trash::delete(&path).map_err(|e| format!("{}: {e}", tr("No se pudo enviar a la papelera", "Could not send to the Recycle Bin")))?;
                        app.undo.lock().unwrap().push(Undo::Trashed { from: path });
                        Ok(json!({ "removed": true, "msg": tr("Enviado a la papelera", "Sent to the Recycle Bin") }))
                    }
                }
                _ => Err(tr("Acción desconocida", "Unknown action").into()),
            }
        }
        "undo" => {
            let cfg = app.config()?;
            let last = app.undo.lock().unwrap().pop().ok_or(tr("No hay nada que deshacer.", "There is nothing to undo."))?;
            match last {
                Undo::Moved { from, to } => {
                    let dest = unique_target(from.clone());
                    move_path(&to, &dest)?;
                    Ok(json!({ "path": dest.to_string_lossy(), "msg": tr("Acción deshecha", "Action undone") }))
                }
                Undo::Kept { path } => {
                    app.persist.lock().unwrap().kept.entry(cfg.source).or_default().remove(&*path.to_string_lossy());
                    app.save();
                    Ok(json!({ "path": path.to_string_lossy(), "msg": tr("Marca eliminada", "Mark removed") }))
                }
                Undo::Trashed { from } => {
                    restore_from_trash(std::slice::from_ref(&from))?;
                    Ok(json!({ "path": from.to_string_lossy(), "msg": tr("Restaurado desde la papelera", "Restored from the Recycle Bin") }))
                }
                // Lotes: la interfaz vuelve a leer la carpeta actual (los elementos pueden estar en varias).
                Undo::MovedMany(pairs) => {
                    let (mut ok, mut bad) = (0, 0);
                    for (from, to) in pairs.iter().rev() {
                        match move_path(to, &unique_target(from.clone())) {
                            Ok(()) => ok += 1,
                            Err(_) => bad += 1,
                        }
                    }
                    if bad > 0 {
                        return Err(format!("{}: {ok}. {}: {bad}.", tr("Elementos restaurados", "Items restored"), tr("No se pudieron restaurar", "Could not be restored")));
                    }
                    Ok(json!({ "path": "", "msg": format!("{}: {ok}", tr("Acción deshecha. Elementos", "Action undone. Items")) }))
                }
                Undo::TrashedMany(paths) => {
                    let n = restore_from_trash(&paths)?;
                    Ok(json!({ "path": "", "msg": format!("{}: {n}", tr("Restaurados desde la papelera", "Restored from the Recycle Bin")) }))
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
                return Err(tr("El elemento ya no existe.", "The item no longer exists.").into());
            }
            // `raw_arg`: Explorer no entiende el entrecomillado que `arg` aplica al argumento entero
            // (`"/select,C: b"`) y abría "Documentos" sin seleccionar nada.
            std::process::Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", p.replace('/', "\\")))
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(json!({}))
        }
        // Herramientas sobre una carpeta. Las subcarpetas solo entran en los duplicados si se pide.
        "find_empty_dirs" => {
            let cfg = app.config()?;
            let dir = PathBuf::from(s(&a, "path"));
            if !dir.is_dir() {
                return Err(tr("La carpeta ya no existe.", "The folder no longer exists.").into());
            }
            let (_, mut tops) = scan_empty(&dir, &cfg);
            tops.sort();
            Ok(json!({ "dirs": tops.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>() }))
        }
        "find_duplicates" => {
            let cfg = app.config()?;
            let dir = PathBuf::from(s(&a, "path"));
            if !dir.is_dir() {
                return Err(tr("La carpeta ya no existe.", "The folder no longer exists.").into());
            }
            let recursive = a.get("recursive").and_then(Value::as_bool).unwrap_or(false);
            let (scanned, groups) = find_duplicates(&dir, &cfg, recursive);
            let groups: Vec<Value> = groups
                .iter()
                .map(|g| {
                    json!({
                        "size": g[0].size,
                        "files": g.iter().map(|f| json!({
                            "path": f.path.to_string_lossy(),
                            "name": f.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                            "modified": f.modified,
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect();
            Ok(json!({ "scanned": scanned, "groups": groups }))
        }
        // Descarta varios elementos a la vez, como «descartar» (carpeta de eliminación o papelera),
        // y se deshace de una sola vez.
        "discard_many" => {
            let cfg = app.config()?;
            let paths: Vec<PathBuf> = a
                .get("paths")
                .and_then(Value::as_array)
                .map(|v| v.iter().filter_map(Value::as_str).map(PathBuf::from).collect())
                .unwrap_or_default();
            if paths.iter().any(|p| !within_source(&cfg, p)) {
                return Err(tr("Alguno de los elementos no está dentro de la carpeta explorada.", "Some items are not inside the folder being reviewed.").into());
            }
            let paths: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
            if paths.is_empty() {
                return Err(tr("Los elementos ya no existen.", "The items no longer exist.").into());
            }
            if let Some(t) = &cfg.trash {
                let (mut done, mut failed) = (vec![], 0);
                for p in paths {
                    let to = target_in(&cfg, &p, t);
                    match move_path(&p, &to) {
                        Ok(()) => done.push((p, to)),
                        Err(_) => failed += 1,
                    }
                }
                let n = done.len();
                if n > 0 {
                    app.undo.lock().unwrap().push(Undo::MovedMany(done));
                }
                Ok(json!({ "done": n, "failed": failed }))
            } else {
                let n = paths.len();
                trash::delete_all(&paths).map_err(|e| format!("{}: {e}", tr("No se pudo enviar a la papelera", "Could not send to the Recycle Bin")))?;
                app.undo.lock().unwrap().push(Undo::TrashedMany(paths));
                Ok(json!({ "done": n, "failed": 0 }))
            }
        }
        // Portapapeles: archivo o carpeta (CF_HDROP, se pega en el Explorador y en otras apps) y texto.
        "copy_file" => {
            let p = s(&a, "path").replace('/', "\\");
            if !Path::new(&p).exists() {
                return Err(tr("El elemento ya no existe.", "The item no longer exists.").into());
            }
            let _clip = clipboard_win::Clipboard::new_attempts(10)
                .map_err(|e| format!("{}: {e}", tr("No se pudo abrir el portapapeles", "Could not open the clipboard")))?;
            clipboard_win::raw::set_file_list_with(&[p.as_str()], clipboard_win::options::DoClear)
                .map_err(|e| format!("{}: {e}", tr("No se pudo copiar al portapapeles", "Could not copy to the clipboard")))?;
            Ok(json!({}))
        }
        "copy_text" => {
            clipboard_win::set_clipboard_string(&s(&a, "text"))
                .map_err(|e| format!("{}: {e}", tr("No se pudo copiar al portapapeles", "Could not copy to the clipboard")))?;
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
        _ => Err(format!("{}: {cmd}", tr("Comando desconocido", "Unknown command"))),
    }
}

// ───────────────────────── Seguridad ─────────────────────────
// Lo que se previsualiza no es de fiar, y la página de la app puede mover y borrar archivos.

const APP_URL: &str = "http://app.localhost/";

/// La ventana solo puede estar en la propia interfaz: ni webs, ni archivos, ni lo que sirve `/file`.
fn allowed_navigation(url: &str) -> bool {
    url.strip_prefix(APP_URL).is_some_and(|rest| rest.is_empty() || rest.starts_with('#'))
}

/// Política de contenido de la interfaz: solo se ejecutan sus propios scripts (nada incrustado en un
/// archivo ni enlaces `javascript:`) y no se carga nada de fuera.
fn content_policy(nonce: &str) -> String {
    format!(
        "default-src 'none'; \
         script-src {APP_URL}i18n.js {APP_URL}viewer3d.js {APP_URL}docview.js 'nonce-{nonce}'; \
         style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; \
         font-src 'self' data: blob:; connect-src 'self' data: blob:; frame-src 'self'; \
         base-uri 'none'; form-action 'none'"
    )
}

/// La interfaz, con un número de un solo uso que autoriza su script incrustado.
fn index_resp() -> Response<Vec<u8>> {
    let nonce = format!("{:016x}", RandomState::new().hash_one(Instant::now()));
    let html = INDEX_HTML.replacen("<script>", &format!("<script nonce=\"{nonce}\">"), 1);
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::CONTENT_SECURITY_POLICY, content_policy(&nonce))
        .body(html.into_bytes())
        .unwrap()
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
        .header(header::CONTENT_TYPE, mime.as_str())
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    // Un HTML o SVG abierto como documento se ejecutaría con los permisos de la app. Como imagen o texto no cambia.
    if ["html", "xml", "svg"].iter().any(|t| mime.contains(t)) {
        b = b.header(header::CONTENT_SECURITY_POLICY, "sandbox");
    }
    if status == 206 {
        b = b.header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"));
    }
    b.body(buf).unwrap()
}

fn handle(app: &App, req: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = req.uri().path().to_string();
    if path == "/" {
        return index_resp();
    }
    if path == "/licenses.txt" {
        let text = format!("{LICENSE}

{THIRD_PARTY}");
        return text_resp(200, "text/plain; charset=utf-8", text.into_bytes());
    }
    if path == "/logo.png" {
        return text_resp(200, "image/png", LOGO_PNG.to_vec());
    }
    if path == "/i18n.js" {
        return text_resp(200, "text/javascript; charset=utf-8", I18N_JS.as_bytes().to_vec());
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

/// ¿Está Windows en español? Para avisos anteriores a la interfaz, que es quien fija el idioma.
fn windows_in_spanish() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        safe fn GetUserDefaultUILanguage() -> u16;
    }
    const LANG_SPANISH: u16 = 0x0a;
    GetUserDefaultUILanguage() & 0x3ff == LANG_SPANISH // los 10 bits bajos son el idioma, sin la región
}

/// Aviso nativo cuando no se puede crear el webview: sin él no hay interfaz ni consola donde decirlo.
fn report_webview_error(error: &wry::Error) {
    ENGLISH.store(!windows_in_spanish(), Ordering::Relaxed);
    // Sin runtime, la consulta de versión falla o no devuelve nada; en otro caso el problema es distinto.
    let installed = wry::webview_version().is_ok_and(|v| !v.is_empty());
    let message = if installed {
        format!("{}

{error}", tr("No se pudo iniciar la interfaz de la aplicación.", "The application interface could not be started."))
    } else {
        tr(
            "Falta Microsoft Edge WebView2 Runtime. Instálalo para poder usar Basureador.",
            "Microsoft Edge WebView2 Runtime is missing. Install it to use Basureador.",
        )
        .into()
    };
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Basureador")
        .set_description(message)
        .show();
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
        .with_navigation_handler(|url| allowed_navigation(&url))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_url(APP_URL)
        .build(&window)
        .inspect_err(|e| {
            window.set_visible(false); // no dejar detrás del aviso una ventana vacía
            report_webview_error(e);
        })?;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("basureador-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn cfg(source: &Path) -> Config {
        Config { source: source.to_string_lossy().to_string(), dest: None, trash: None, keep_structure: true }
    }

    #[test]
    fn carpetas_vacias_solo_las_mas_externas() {
        let r = tmp("vacias");
        fs::create_dir_all(r.join("a/b/c")).unwrap(); // a, b y c vacías: solo se reporta «a»
        fs::create_dir_all(r.join("solo_ini")).unwrap();
        fs::write(r.join("solo_ini/desktop.ini"), "x").unwrap(); // el ruido del sistema no cuenta
        fs::create_dir_all(r.join("llena/vacia")).unwrap();
        fs::write(r.join("llena/f.txt"), "x").unwrap(); // «llena» no se toca; «vacia» sí
        let (_, mut tops) = scan_empty(&r, &cfg(&r));
        tops.sort();
        let rel: Vec<_> = tops.iter().map(|p| p.strip_prefix(&r).unwrap().to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(rel, ["a", "llena/vacia", "solo_ini"]);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn carpetas_vacias_respeta_destino_y_eliminacion() {
        let r = tmp("excluidas");
        fs::create_dir_all(r.join("destino")).unwrap();
        fs::create_dir_all(r.join("otra")).unwrap();
        let c = Config { dest: Some(r.join("destino").to_string_lossy().to_string()), ..cfg(&r) };
        let (_, tops) = scan_empty(&r, &c);
        assert_eq!(tops, [r.join("otra")]);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn duplicados_por_contenido() {
        let r = tmp("dups");
        fs::create_dir_all(r.join("sub")).unwrap();
        let big = vec![7u8; 300_000];
        fs::write(r.join("foto.bin"), &big).unwrap();
        fs::write(r.join("sub/foto (1).bin"), &big).unwrap();
        let mut distinto = big.clone(); // mismo tamaño y mismos primeros 64 KB, pero distinto al final
        *distinto.last_mut().unwrap() = 8;
        fs::write(r.join("casi.bin"), &distinto).unwrap();
        fs::write(r.join("vacio1"), b"").unwrap(); // los archivos de 0 bytes se ignoran
        fs::write(r.join("vacio2"), b"").unwrap();
        fs::write(r.join("a.txt"), "hola").unwrap();
        fs::write(r.join("b.txt"), "hola").unwrap();
        let (scanned, groups) = find_duplicates(&r, &cfg(&r), true);
        assert_eq!(scanned, 5);
        assert_eq!(groups.len(), 2);
        let names: Vec<Vec<String>> = groups
            .iter()
            .map(|g| g.iter().map(|f| f.path.file_name().unwrap().to_string_lossy().to_string()).collect())
            .collect();
        assert_eq!(names[0], ["foto.bin", "foto (1).bin"]); // el original sugerido no es la copia numerada
        assert_eq!(names[1].len(), 2);
        assert!(!names.iter().flatten().any(|n| n == "casi.bin"));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn duplicados_sin_subcarpetas() {
        let r = tmp("dups-planos");
        fs::create_dir_all(r.join("sub")).unwrap();
        fs::write(r.join("a.txt"), "hola").unwrap();
        fs::write(r.join("sub/a.txt"), "hola").unwrap(); // igual, pero en otra carpeta
        fs::write(r.join("sub/b.txt"), "hola").unwrap();
        let (scanned, groups) = find_duplicates(&r, &cfg(&r), false);
        assert_eq!((scanned, groups.len()), (1, 0));
        fs::write(r.join("a (1).txt"), "hola").unwrap();
        let (scanned, groups) = find_duplicates(&r, &cfg(&r), false);
        assert_eq!((scanned, groups.len()), (2, 1));
        assert!(groups[0].iter().all(|f| f.path.parent() == Some(r.as_path())));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn solo_se_navega_a_la_interfaz() {
        assert!(allowed_navigation("http://app.localhost/"));
        assert!(allowed_navigation("http://app.localhost/#marcador"));
        for url in ["https://example.com/", "http://app.localhost.example.com/", "http://app.localhost/file?p=a.html", "file:///C:/a.html"] {
            assert!(!allowed_navigation(url), "{url}");
        }
    }

    #[test]
    fn la_interfaz_lleva_su_politica_de_contenido() {
        let res = index_resp();
        let policy = res.headers()[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        let nonce = policy.split("'nonce-").nth(1).unwrap().split('\'').next().unwrap();
        assert!(String::from_utf8_lossy(res.body()).contains(&format!("<script nonce=\"{nonce}\">")));
    }

    fn junction(link: &Path, target: &Path) {
        let st = std::process::Command::new("cmd").arg("/c").arg("mklink").arg("/J").arg(link).arg(target).output().unwrap();
        assert!(st.status.success(), "mklink: {}", String::from_utf8_lossy(&st.stdout));
    }

    #[test]
    fn enlaces_rotos_y_ocultos_no_se_listan() {
        let r = tmp("enlaces");
        let destino = r.join("destino");
        fs::create_dir_all(&destino).unwrap();
        let sano = r.join("sano");
        let roto = r.join("roto");
        let oculto = r.join("Mi música");
        junction(&sano, &destino);
        junction(&oculto, &destino);
        let tmp_destino = r.join("temporal");
        fs::create_dir_all(&tmp_destino).unwrap();
        junction(&roto, &tmp_destino);
        fs::remove_dir(&tmp_destino).unwrap(); // ahora «roto» apunta a algo que no existe
        // «Mi música» como la crea Windows: oculta y de sistema
        assert!(std::process::Command::new("attrib").args(["+h", "+s", "/l"]).arg(&oculto).status().unwrap().success());

        assert!(listable_metadata(&r.join("destino")).is_some());
        assert!(listable_metadata(&sano).is_some_and(|m| m.is_dir()), "un enlace sano se sigue listando");
        assert!(listable_metadata(&roto).is_none(), "un enlace roto no se lista");
        assert!(listable_metadata(&oculto).is_none(), "un enlace oculto del sistema no se lista");
        let _ = fs::remove_dir(&sano);
        let _ = fs::remove_dir(&roto);
        let _ = fs::remove_dir(&oculto);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn rutas_dentro_de_la_carpeta_explorada() {
        let c = Config { source: "C:\\Users\\x\\Descargas".into(), dest: None, trash: None, keep_structure: true };
        assert!(within_source(&c, Path::new("C:\\Users\\x\\Descargas\\a\\b.txt")));
        assert!(within_source(&c, Path::new("c:/users/x/descargas/a")));
        assert!(!within_source(&c, Path::new("C:\\Users\\x\\Descargas")));
        assert!(!within_source(&c, Path::new("C:\\Users\\x\\DescargasOtra\\a")));
        assert!(!within_source(&c, Path::new("C:\\Windows\\a")));
    }
}

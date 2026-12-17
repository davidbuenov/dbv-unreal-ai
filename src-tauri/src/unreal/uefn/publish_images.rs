// =============================================================================
// DBV Unreal AI — Imágenes de la ficha de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-157
//
// Las imágenes que pide el Creator Portal (`KINDS`, vistas el 2026-12-15), en `dbv-unreal-ai/publish/`:
//   · `capturas/`: las tomas originales, que nunca se modifican. `imagenes/`: las listas para subir, una por tipo
//     (`horizontal.png`, `logotipo.png`…).
//   · `check`: estado de cada tipo (correcta, aviso o falta) y los ficheros que no encajan con ninguno, con sus medidas.
//   · `fit`: recorta con la proporción exacta (centrado o el recorte que se pida), redimensiona con Lanczos al tamaño
//     exacto y guarda en `imagenes/`. Nunca estira, nunca añade bandas y amplía como mucho un 1 %. Si el PNG pasa del peso, JPG con
//     la calidad justa; el logotipo siempre PNG. Al guardar un tipo se borra su otra extensión.
//   · `compose`: pone `logotipo.png` sobre la horizontal o la vertical y guarda la versión con logotipo.
//   · `capture`: la vista del editor a 3840×2160 (`CaptureActiveEditorView`, visto en S193) en `capturas/`.
//   · Rutas: el origen es un nombre dentro de `publish/` (sin `..` ni rutas absolutas) y el destino lo fija el tipo.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use base64::Engine;
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader};
use serde::Serialize;
use serde_json::{json, Value};

use crate::unreal::mcp_client::McpSession;

pub const IMAGES: &str = "uefn_publish_images";
pub const FIT: &str = "uefn_publish_fit_image";
pub const CAPTURE: &str = "uefn_publish_capture";
pub const PUBLISH_DIR: &str = "dbv-unreal-ai/publish";
const CAPTURES: &str = "capturas";
const READY: &str = "imagenes";
const MB: u64 = 1024 * 1024;
const SCENE: &str = "SceneCaptureToolset.SceneCaptureToolset";
/// La mayor resolución comprobada en vivo (S193): 4K exacto.
const CAPTURE_SIZE: (u32, u32) = (3840, 2160);
const EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];

/// Un tipo de imagen del Creator Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kind {
    pub id: &'static str,
    pub width: u32,
    pub height: u32,
    pub max_bytes: u64,
    /// PNG con transparencia (el logotipo).
    pub transparent: bool,
    pub required: bool,
    /// Medidas sin confirmar en el Creator Portal (P-44): se avisa, no se bloquea.
    pub unconfirmed: bool,
    /// Versión con logotipo de otro tipo: se compone, no se recorta.
    pub logo_over: Option<&'static str>,
}

const fn kind(id: &'static str, width: u32, height: u32, max_bytes: u64, required: bool) -> Kind {
    Kind { id, width, height, max_bytes, transparent: false, required, unconfirmed: false, logo_over: None }
}

/// La tabla de REQ-157, en un solo sitio.
pub const KINDS: [Kind; 9] = [
    kind("horizontal", 1920, 1080, 5 * MB, true),
    Kind { logo_over: Some("horizontal"), ..kind("horizontal-logo", 1920, 1080, 5 * MB, true) },
    kind("vertical", 1440, 1920, 5 * MB, true),
    Kind { logo_over: Some("vertical"), ..kind("vertical-logo", 1440, 1920, 5 * MB, true) },
    Kind { transparent: true, ..kind("logotipo", 1440, 608, 5 * MB, true) },
    Kind { unconfirmed: true, ..kind("partida-1", 1920, 1080, 5 * MB, false) },
    Kind { unconfirmed: true, ..kind("partida-2", 1920, 1080, 5 * MB, false) },
    Kind { unconfirmed: true, ..kind("partida-3", 1920, 1080, 5 * MB, false) },
    kind("sala", 2048, 1024, 10 * MB, false),
];

pub fn kind_of(id: &str) -> Option<Kind> {
    KINDS.iter().copied().find(|k| k.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageStatus {
    Ok,
    Warning,
    Missing,
    Optional,
}

/// Lo medido de un fichero de imagen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measured {
    /// Relativo a `publish/`, con `/`.
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub format: String,
    pub transparent: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageCheck {
    pub kind: Kind,
    pub status: ImageStatus,
    pub file: Option<Measured>,
    pub problems: Vec<String>,
}

/// Un fichero de `publish/` que no es la imagen de ningún tipo, y a qué tipo se parece por medidas.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unmatched {
    pub file: Measured,
    pub reason: String,
    pub fits: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagesReport {
    pub images: Vec<ImageCheck>,
    pub unmatched: Vec<Unmatched>,
    pub captures: Vec<Measured>,
}

fn publish_dir(project_dir: &Path) -> PathBuf {
    project_dir.join(PUBLISH_DIR)
}

fn is_image(path: &Path) -> bool {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| EXTENSIONS.contains(&e.as_str()))
}

/// Mide un fichero sin cargarlo entero, salvo para saber si tiene transparencia. @spec REQ-157
pub fn measure(publish: &Path, path: &Path) -> Option<Measured> {
    let reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let format = reader.format()?;
    let (width, height) = reader.into_dimensions().ok()?;
    let transparent = format == ImageFormat::Png && image::open(path).ok().is_some_and(|img| img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p[3] < 255));
    let name = match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        _ => "other",
    };
    Some(Measured {
        file: path.strip_prefix(publish).unwrap_or(path).to_string_lossy().replace('\\', "/"),
        width,
        height,
        bytes: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        format: name.to_string(),
        transparent,
    })
}

/// Estado de un tipo con su fichero (o sin él). @spec REQ-157
pub fn judge(kind: Kind, file: Option<Measured>) -> ImageCheck {
    let Some(found) = file else {
        let status = if kind.required { ImageStatus::Missing } else { ImageStatus::Optional };
        return ImageCheck { kind, status, file: None, problems: Vec::new() };
    };
    let mut problems = Vec::new();
    if (found.width, found.height) != (kind.width, kind.height) {
        problems.push(format!("it is {}x{}, it must be {}x{}", found.width, found.height, kind.width, kind.height));
    }
    if found.bytes > kind.max_bytes {
        problems.push(format!("it weighs {:.1} MB, the limit is {} MB", found.bytes as f64 / MB as f64, kind.max_bytes / MB));
    }
    if kind.transparent && found.format != "png" {
        problems.push("the logo must be a PNG".to_string());
    } else if kind.transparent && !found.transparent {
        problems.push("the logo has no transparent background".to_string());
    }
    let status = if problems.is_empty() { ImageStatus::Ok } else { ImageStatus::Warning };
    ImageCheck { kind, status, file: Some(found), problems }
}

/// Lo más que se amplía una toma: un 1 %, para capturas de pantalla a las que les faltan unos píxeles (1915×1070
/// para 1920×1080). Decidido por el usuario el 2026-12-17. @spec REQ-157
pub const MAX_ENLARGE: f64 = 0.01;

/// ¿Llega `side` a `target` ampliando como mucho `MAX_ENLARGE`?
fn reaches(side: u32, target: u32) -> bool {
    side as f64 * (1.0 + MAX_ENLARGE) >= target as f64
}

/// Los tipos cuyas medidas coinciden con las de un fichero (o les faltan como mucho un 1 %).
fn fits(width: u32, height: u32) -> Vec<&'static str> {
    KINDS.iter().filter(|k| k.logo_over.is_none() && width <= k.width && height <= k.height && reaches(width, k.width) && reaches(height, k.height)).map(|k| k.id).collect()
}

fn images_in(dir: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.is_file() && is_image(p)).collect()).unwrap_or_default();
    list.sort();
    list
}

/// Estado de las imágenes de la ficha. Solo lee. @spec REQ-157
pub fn check(project_dir: &Path) -> ImagesReport {
    let publish = publish_dir(project_dir);
    let ready = images_in(&publish.join(READY));
    let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let images = KINDS.iter().map(|k| judge(*k, ready.iter().find(|p| stem(p) == k.id).and_then(|p| measure(&publish, p)))).collect();
    let mut unmatched: Vec<Unmatched> = ready
        .iter()
        .filter(|p| kind_of(&stem(p)).is_none())
        .filter_map(|p| measure(&publish, p))
        .map(|m| Unmatched { reason: format!("the name does not match any image type ({})", KINDS.iter().map(|k| k.id).collect::<Vec<_>>().join(", ")), fits: fits(m.width, m.height), file: m })
        .collect();
    unmatched.extend(images_in(&publish).iter().filter_map(|p| measure(&publish, p)).map(|m| Unmatched { reason: format!("it is in publish/, not in publish/{READY}/"), fits: fits(m.width, m.height), file: m }));
    let captures = images_in(&publish.join(CAPTURES)).iter().filter_map(|p| measure(&publish, p)).collect();
    ImagesReport { images, unmatched, captures }
}

/// El informe en texto para la IA. @spec REQ-157
pub fn render(report: &ImagesReport) -> String {
    let lines: Vec<String> = report.images.iter().map(|c| {
        let state = match c.status {
            ImageStatus::Ok => "OK",
            ImageStatus::Warning => "WARNING",
            ImageStatus::Missing => "MISSING",
            ImageStatus::Optional => "optional, not there",
        };
        let file = c.file.as_ref().map(|f| format!(" publish/{} ({}x{}, {}, {:.1} MB)", f.file, f.width, f.height, f.format, f.bytes as f64 / MB as f64)).unwrap_or_default();
        let problems = if c.problems.is_empty() { String::new() } else { format!(": {}", c.problems.join("; ")) };
        let note = if c.kind.transparent { ", transparent PNG" } else if c.kind.unconfirmed { ", size not confirmed in the Creator Portal" } else { "" };
        format!("- {} ({}x{}{note}): {state}{file}{problems}", c.kind.id, c.kind.width, c.kind.height)
    }).collect();
    let others: Vec<String> = report.unmatched.iter().map(|u| format!("- publish/{} ({}x{}): {}{}", u.file.file, u.file.width, u.file.height, u.reason, if u.fits.is_empty() { String::new() } else { format!("; its size fits {}", u.fits.join(", ")) })).collect();
    let captures: Vec<String> = report.captures.iter().map(|c| format!("- publish/{} ({}x{})", c.file, c.width, c.height)).collect();
    let section = |title: &str, list: &[String]| if list.is_empty() { String::new() } else { format!("\n{title}:\n{}", list.join("\n")) };
    format!(
        "Island page images in dbv-unreal-ai/publish/{READY}/:\n{}{}{}\nThe app cannot see Epic's rules in an image (no V-Bucks, levels, Epic logos, real people, blood…) and never says an image complies. A generated image must show the island as it really is.",
        lines.join("\n"),
        section("Files that are not an island page image", &others),
        section(&format!("Shots in publish/{CAPTURES}/ (never modified)"), &captures)
    )
}

// ─── Escribir ────────────────────────────────────────────────────────────────

/// Un recorte en píxeles de la imagen de origen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Dónde va el logotipo, en píxeles de la imagen final: esquina superior izquierda y ancho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Placement {
    pub x: u32,
    pub y: u32,
    pub width: u32,
}

/// El origen dentro de `publish/`: sin `..`, sin rutas absolutas y que exista dentro. @spec REQ-157
pub fn source_path(project_dir: &Path, source: &str) -> Result<PathBuf, String> {
    let clean = source.replace('\\', "/");
    let parts: Vec<&str> = clean.split('/').collect();
    if clean.is_empty() || clean.starts_with('/') || clean.contains(':') || parts.iter().any(|p| p.is_empty() || *p == "." || *p == ".." || p.starts_with('.')) {
        return Err(format!("{source}: give a file name inside dbv-unreal-ai/publish/ (for example capturas/toma.png), without '..'"));
    }
    let publish = publish_dir(project_dir);
    let path = publish.join(&clean);
    let real = path.canonicalize().map_err(|_| format!("{source}: there is no such file in dbv-unreal-ai/publish/"))?;
    let root = publish.canonicalize().map_err(|e| e.to_string())?;
    if !real.starts_with(&root) || !is_image(&real) {
        return Err(format!("{source}: it must be a PNG or JPG inside dbv-unreal-ai/publish/"));
    }
    Ok(real)
}

/// El mayor recorte centrado con la proporción de `kind`. @spec REQ-157
pub fn centered(width: u32, height: u32, kind: &Kind) -> Crop {
    let (w, h) = (width as u64, height as u64);
    let (kw, kh) = (kind.width as u64, kind.height as u64);
    let (cw, ch) = if w * kh > h * kw { (h * kw / kh, h) } else { (w, w * kh / kw) };
    Crop { x: ((w - cw) / 2) as u32, y: ((h - ch) / 2) as u32, width: cw as u32, height: ch as u32 }
}

/// Comprueba un recorte: dentro de la imagen, con la proporción del tipo (un píxel de redondeo) y sin ampliar más
/// de `MAX_ENLARGE`.
pub fn crop_problem(width: u32, height: u32, crop: &Crop, kind: &Kind) -> Option<String> {
    let inside = crop.width > 0 && crop.height > 0 && crop.x as u64 + crop.width as u64 <= width as u64 && crop.y as u64 + crop.height as u64 <= height as u64;
    let expected = (crop.width as u64 * kind.height as u64) as f64 / kind.width as f64;
    let ratio = (crop.height as f64 - expected).abs() <= 1.0 + expected * 0.002;
    let problem = if !inside {
        Some(format!("the crop goes outside the {width}x{height} image"))
    } else if !ratio {
        Some(format!("the crop must have the {}:{} shape of {}; stretching is not allowed", kind.width, kind.height, kind.id))
    } else if !reaches(crop.width, kind.width) || !reaches(crop.height, kind.height) {
        Some(format!("the crop is {}x{}, smaller than {}x{}: the app enlarges an image at most 1 %. Take a bigger shot (the app can capture the editor view at {}x{})", crop.width, crop.height, kind.width, kind.height, CAPTURE_SIZE.0, CAPTURE_SIZE.1))
    } else {
        None
    };
    problem
}

/// Codifica para `kind`: PNG si cabe en el peso; si no, JPG con la mayor calidad que quepa (nunca el logotipo).
pub fn encode(image: &DynamicImage, kind: &Kind) -> Result<(Vec<u8>, &'static str), String> {
    let mut png = Vec::new();
    let source = if kind.transparent { image.clone() } else { DynamicImage::ImageRgb8(image.to_rgb8()) };
    source.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).map_err(|e| e.to_string())?;
    if png.len() as u64 <= kind.max_bytes {
        return Ok((png, "png"));
    }
    if kind.transparent {
        return Err(format!("the logo PNG weighs more than {} MB; simplify it", kind.max_bytes / MB));
    }
    let rgb = image.to_rgb8();
    for quality in (60..=95).rev().step_by(5) {
        let mut jpg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, quality).encode_image(&rgb).map_err(|e| e.to_string())?;
        if jpg.len() as u64 <= kind.max_bytes {
            return Ok((jpg, "jpg"));
        }
    }
    Err(format!("even as a JPG the image weighs more than {} MB", kind.max_bytes / MB))
}

/// Guarda en `imagenes/<tipo>.<ext>` y borra la otra extensión del mismo tipo (solo en `imagenes/`).
fn save(project_dir: &Path, kind: &Kind, bytes: &[u8], extension: &str) -> Result<String, String> {
    let dir = publish_dir(project_dir).join(READY);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(format!("{}.{extension}", kind.id));
    crate::paths::replace_file(&target.with_extension(format!("{extension}.tmp")), &target, bytes).map_err(|e| e.to_string())?;
    for other in EXTENSIONS.iter().filter(|e| **e != extension) {
        let _ = std::fs::remove_file(dir.join(format!("{}.{other}", kind.id)));
    }
    Ok(format!("{READY}/{}.{extension}", kind.id))
}

/// Recorta `source` para `kind` y la guarda lista para subir. Nunca estira ni añade bandas; amplía como mucho un 1 %. @spec REQ-157
pub fn fit(project_dir: &Path, kind_id: &str, source: &str, crop: Option<Crop>) -> Result<String, String> {
    let kind = kind_of(kind_id).filter(|k| k.logo_over.is_none()).ok_or_else(|| format!("{kind_id}: not an image type that is cropped (use one of horizontal, vertical, logotipo, partida-1..3, sala; the -logo versions are composed)"))?;
    let path = source_path(project_dir, source)?;
    let image = image::open(&path).map_err(|e| format!("{source}: {e}"))?;
    let (width, height) = image.dimensions();
    let crop = crop.unwrap_or_else(|| centered(width, height, &kind));
    if let Some(problem) = crop_problem(width, height, &crop, &kind) {
        return Err(problem);
    }
    let cut = image.crop_imm(crop.x, crop.y, crop.width, crop.height);
    let sized = cut.resize_exact(kind.width, kind.height, image::imageops::FilterType::Lanczos3);
    let (bytes, extension) = encode(&sized, &kind)?;
    let saved = save(project_dir, &kind, &bytes, extension)?;
    Ok(format!("Saved dbv-unreal-ai/publish/{saved} ({}x{}, {extension}, {:.1} MB) from publish/{source}, crop {}x{} at ({}, {}).", kind.width, kind.height, bytes.len() as f64 / MB as f64, crop.width, crop.height, crop.x, crop.y))
}

/// Dónde va el logotipo si no se dice: centrado abajo, a la mitad del ancho.
pub fn default_placement(base: &Kind, logo: (u32, u32)) -> Placement {
    let width = (base.width / 2).min(logo.0);
    let height = (logo.1 as u64 * width as u64 / logo.0.max(1) as u64) as u32;
    Placement { x: (base.width - width) / 2, y: base.height.saturating_sub(height + base.height / 12), width }
}

/// Pone `logotipo.png` sobre la ilustración del tipo base y guarda la versión con logotipo. @spec REQ-157
pub fn compose(project_dir: &Path, kind_id: &str, placement: Option<Placement>) -> Result<String, String> {
    let kind = kind_of(kind_id).filter(|k| k.logo_over.is_some()).ok_or_else(|| format!("{kind_id}: only horizontal-logo and vertical-logo are composed"))?;
    let base_kind = kind.logo_over.and_then(kind_of).ok_or("no base image type")?;
    let report = check(project_dir);
    let ready = |id: &str| report.images.iter().find(|c| c.kind.id == id).cloned();
    let base = ready(base_kind.id).filter(|c| c.status == ImageStatus::Ok).and_then(|c| c.file).ok_or_else(|| format!("prepare {} first: it is missing or not correct", base_kind.id))?;
    let logo = ready("logotipo").filter(|c| c.status == ImageStatus::Ok).and_then(|c| c.file).ok_or("prepare a correct logotipo.png first (1440x608, transparent PNG)")?;
    let publish = publish_dir(project_dir);
    let mut canvas = image::open(publish.join(&base.file)).map_err(|e| e.to_string())?.to_rgba8();
    let logo_image = image::open(publish.join(&logo.file)).map_err(|e| e.to_string())?;
    let place = placement.unwrap_or_else(|| default_placement(&base_kind, (logo.width, logo.height)));
    let width = place.width.min(logo.width).max(1);
    let height = (logo.height as u64 * width as u64 / logo.width as u64) as u32;
    if place.x as u64 + width as u64 > base_kind.width as u64 || place.y as u64 + height as u64 > base_kind.height as u64 {
        return Err(format!("the logo ({width}x{height} at {}, {}) goes outside the {}x{} image", place.x, place.y, base_kind.width, base_kind.height));
    }
    let scaled = logo_image.resize_exact(width, height, image::imageops::FilterType::Lanczos3).to_rgba8();
    image::imageops::overlay(&mut canvas, &scaled, place.x as i64, place.y as i64);
    let (bytes, extension) = encode(&DynamicImage::ImageRgba8(canvas), &kind)?;
    let saved = save(project_dir, &kind, &bytes, extension)?;
    Ok(format!("Saved dbv-unreal-ai/publish/{saved}: {} with the logo {width}x{height} at ({}, {}).", base_kind.id, place.x, place.y))
}

/// Captura la vista del editor a 3840×2160 y la guarda en `capturas/`. @spec REQ-157
pub fn capture(url: &str, project_dir: &Path) -> Result<String, String> {
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let args = json!({ "mode": "Lit", "options": { "width": CAPTURE_SIZE.0, "height": CAPTURE_SIZE.1 } });
    let result = session.call_toolset_tool(SCENE, "CaptureActiveEditorView", args, Duration::from_secs(120)).map_err(|e| e.to_string())?;
    if result.is_error {
        return Err(super::publish::failure_message(&result.text));
    }
    let image = result.images.first().ok_or("UEFN returned no image")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(&image.data).map_err(|e| e.to_string())?;
    let decoded = image::load_from_memory(&bytes).map_err(|e| format!("the capture is not a valid image: {e}"))?;
    let dir = publish_dir(project_dir).join(CAPTURES);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let file = dir.join(format!("editor-{stamp}.png"));
    std::fs::write(&file, &bytes).map_err(|e| e.to_string())?;
    Ok(format!("Saved publish/{CAPTURES}/editor-{stamp}.png ({}x{}). It is the editor view: it does not show the game (players, effects, interface); for that, a capture while playing is better.", decoded.width(), decoded.height()))
}

/// Definiciones de las herramientas de imágenes. @spec REQ-157
pub fn tool_specs() -> Vec<Value> {
    let kinds: Vec<&str> = KINDS.iter().map(|k| k.id).collect();
    vec![
        json!({
            "name": IMAGES,
            "description": "Read-only check of the island page images for the Creator Portal in dbv-unreal-ai/publish/imagenes/ (horizontal 1920x1080, vertical 1440x1920, both also with logo, logotipo 1440x608 transparent PNG, partida-1..3 and sala 2048x1024): each is OK, WARNING or MISSING with size, format, weight and transparency. Also lists files in publish/ that do not match any type, with their sizes, and the shots in publish/capturas/. Call it before proposing shots or generating images.",
            "inputSchema": { "type": "object", "properties": {}, "required": [] },
            "annotations": { "readOnlyHint": true }
        }),
        json!({
            "name": FIT,
            "description": "Prepares one island page image in dbv-unreal-ai/publish/imagenes/. For horizontal, vertical, logotipo, partida-1..3 and sala: crops `source` (a file inside publish/, e.g. capturas/shot.png) to the exact shape, centred or with `crop`, and resizes it with Lanczos; it never stretches or adds bands, and enlarges at most 1 % (a screenshot a few pixels short). For horizontal-logo and vertical-logo: puts logotipo.png over the prepared horizontal or vertical, at `logo` or centred at the bottom. Over the weight limit it saves a JPG, except the logo.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": kinds },
                    "source": { "type": "string", "description": "File inside dbv-unreal-ai/publish/, e.g. capturas/shot.png. Not used for the -logo kinds." },
                    "crop": { "type": "object", "properties": { "x": { "type": "integer" }, "y": { "type": "integer" }, "width": { "type": "integer" }, "height": { "type": "integer" } }, "required": ["x", "y", "width", "height"] },
                    "logo": { "type": "object", "properties": { "x": { "type": "integer" }, "y": { "type": "integer" }, "width": { "type": "integer" } }, "required": ["x", "y", "width"] }
                },
                "required": ["kind"]
            },
            "annotations": { "readOnlyHint": false }
        }),
        json!({
            "name": CAPTURE,
            "description": "Captures the active UEFN editor view at 3840x2160 into dbv-unreal-ai/publish/capturas/. It is the editor view, not the game: no players, effects or interface. Frame the view in UEFN first.",
            "inputSchema": { "type": "object", "properties": {}, "required": [] },
            "annotations": { "readOnlyHint": false }
        }),
    ]
}

/// Ejecuta una herramienta de imágenes. @spec REQ-157
pub fn run(name: &str, args: &Value, url: &str, project_dir: &Path) -> Result<String, String> {
    let result = match name {
        IMAGES => Ok(render(&check(project_dir))),
        FIT => {
            let kind = args.get("kind").and_then(Value::as_str).unwrap_or("");
            let parsed = |key: &str| args.get(key).filter(|v| !v.is_null()).cloned();
            if kind_of(kind).is_some_and(|k| k.logo_over.is_some()) {
                let place = parsed("logo").map(serde_json::from_value::<Placement>).transpose().map_err(|e| format!("logo: {e}"))?;
                compose(project_dir, kind, place)
            } else {
                let source = args.get("source").and_then(Value::as_str).ok_or("source is required: a file inside dbv-unreal-ai/publish/")?;
                let crop = parsed("crop").map(serde_json::from_value::<Crop>).transpose().map_err(|e| format!("crop: {e}"))?;
                fit(project_dir, kind, source, crop)
            }
        }
        CAPTURE => capture(url, project_dir),
        other => Err(format!("unknown image tool: {other}")),
    };
    result
}

#[cfg(test)]
mod tests {
    use super::super::fake_mcp::{recorded_from, serve};
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dbv-images-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(PUBLISH_DIR).join(CAPTURES)).unwrap();
        dir
    }

    fn write_png(path: &Path, width: u32, height: u32, transparent: bool) {
        let image = image::RgbaImage::from_fn(width, height, |x, y| image::Rgba([(x % 251) as u8, (y % 241) as u8, ((x * y) % 239) as u8, if transparent && x < 4 { 0 } else { 255 }]));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        image.save(path).unwrap();
    }

    #[test]
    fn la_tabla_tiene_las_medidas_de_la_spec() {
        let size = |id: &str| kind_of(id).map(|k| (k.width, k.height, k.max_bytes / MB, k.required));
        assert_eq!(size("horizontal"), Some((1920, 1080, 5, true)));
        assert_eq!(size("vertical"), Some((1440, 1920, 5, true)));
        assert_eq!(size("logotipo"), Some((1440, 608, 5, true)));
        assert_eq!(size("sala"), Some((2048, 1024, 10, false)));
        assert!(kind_of("logotipo").unwrap().transparent && kind_of("partida-1").unwrap().unconfirmed);
    }

    #[test]
    fn recorte_centrado_y_nunca_ampliar_ni_estirar() {
        let h = kind_of("horizontal").unwrap();
        assert_eq!(centered(3840, 2160, &h), Crop { x: 0, y: 0, width: 3840, height: 2160 });
        assert_eq!(centered(1376, 768, &kind_of("vertical").unwrap()), Crop { x: 400, y: 0, width: 576, height: 768 });
        assert_eq!(crop_problem(3840, 2160, &Crop { x: 0, y: 0, width: 3840, height: 2160 }, &h), None);
        assert!(crop_problem(1376, 768, &centered(1376, 768, &h), &h).unwrap().contains("at most 1 %"));
        // Una captura de pantalla a la que le faltan unos píxeles vale (amplía un 0,95 %); un 2 % menos, no.
        assert_eq!(crop_problem(1915, 1070, &centered(1915, 1070, &h), &h), None);
        assert!(crop_problem(1882, 1059, &centered(1882, 1059, &h), &h).is_some());
        assert_eq!(fits(1915, 1075), vec!["horizontal", "partida-1", "partida-2", "partida-3"]);
        assert!(fits(1880, 1058).is_empty());
        assert!(crop_problem(3840, 2160, &Crop { x: 0, y: 0, width: 3840, height: 1000 }, &h).unwrap().contains("stretching"));
        assert!(crop_problem(3840, 2160, &Crop { x: 100, y: 0, width: 3840, height: 2160 }, &h).unwrap().contains("outside"));
    }

    #[test]
    fn ajusta_una_toma_grande_y_borra_la_otra_extension() {
        let dir = temp("fit");
        write_png(&dir.join(PUBLISH_DIR).join("capturas/toma.png"), 2400, 1500, false);
        std::fs::create_dir_all(dir.join(PUBLISH_DIR).join(READY)).unwrap();
        std::fs::write(dir.join(PUBLISH_DIR).join("imagenes/horizontal.jpg"), b"old").unwrap();
        let text = fit(&dir, "horizontal", "capturas/toma.png", None).unwrap();
        assert!(text.contains("imagenes/horizontal.png (1920x1080"), "{text}");
        assert!(!dir.join(PUBLISH_DIR).join("imagenes/horizontal.jpg").exists());
        let report = check(&dir);
        assert_eq!(report.images[0].status, ImageStatus::Ok, "{:?}", report.images[0]);
        assert_eq!(report.captures.len(), 1, "the original shot is kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rutas_fuera_de_publish_se_rechazan() {
        let dir = temp("paths");
        for bad in ["../secreto.png", "/etc/x.png", "C:/x.png", "capturas/../../x.png", ".oculto/x.png", ""] {
            assert!(source_path(&dir, bad).is_err(), "{bad}");
        }
        assert!(fit(&dir, "horizontal-logo", "capturas/a.png", None).unwrap_err().contains("composed"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn el_logotipo_sin_transparencia_avisa_y_compone_sobre_la_horizontal() {
        let dir = temp("logo");
        let publish = dir.join(PUBLISH_DIR);
        write_png(&publish.join("imagenes/logotipo.png"), 1440, 608, false);
        assert!(check(&dir).images.iter().find(|c| c.kind.id == "logotipo").unwrap().problems.iter().any(|p| p.contains("transparent")));
        write_png(&publish.join("imagenes/logotipo.png"), 1440, 608, true);
        assert!(compose(&dir, "horizontal-logo", None).unwrap_err().contains("prepare horizontal first"));
        write_png(&publish.join("imagenes/horizontal.png"), 1920, 1080, false);
        let text = compose(&dir, "horizontal-logo", None).unwrap();
        assert!(text.contains("logo 960x405"), "{text}");
        assert_eq!(check(&dir).images[1].status, ImageStatus::Ok);
        assert!(compose(&dir, "horizontal-logo", Some(Placement { x: 1800, y: 0, width: 960 })).unwrap_err().contains("outside"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ficheros_del_usuario_que_no_encajan_salen_con_sus_medidas() {
        let dir = temp("unmatched");
        let publish = dir.join(PUBLISH_DIR);
        write_png(&publish.join("logo_1440x608.png"), 1440, 608, true);
        write_png(&publish.join("imagenes/portada.png"), 1920, 1080, false);
        let report = check(&dir);
        let names: Vec<(&str, Vec<&str>)> = report.unmatched.iter().map(|u| (u.file.file.as_str(), u.fits.clone())).collect();
        assert!(names.contains(&("logo_1440x608.png", vec!["logotipo"])), "{names:?}");
        assert!(names.contains(&("imagenes/portada.png", vec!["horizontal", "partida-1", "partida-2", "partida-3"])), "{names:?}");
        let text = render(&report);
        assert!(text.contains("logotipo (1440x608, transparent PNG): MISSING") && text.contains("its size fits logotipo"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn un_png_pesado_pasa_a_jpg_y_el_logotipo_nunca() {
        let noisy = DynamicImage::ImageRgb8(image::RgbImage::from_fn(1920, 1080, |x, y| {
            let n = x.wrapping_mul(2_654_435_761).wrapping_add(y.wrapping_mul(40_503)) ^ (x * y);
            image::Rgb([n as u8, (n >> 8) as u8, (n >> 16) as u8])
        }));
        let small = Kind { max_bytes: 2 * MB, ..kind_of("horizontal").unwrap() };
        let (_, extension) = encode(&noisy, &small).unwrap();
        assert_eq!(extension, "jpg");
        let logo = Kind { max_bytes: 1024, ..kind_of("logotipo").unwrap() };
        assert!(encode(&noisy, &logo).unwrap_err().contains("logo PNG"));
    }

    /// Con la carpeta de una isla de verdad, solo lee: `DBV_UEFN_PROJECT=<carpeta> cargo test --lib imagenes_en_vivo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn imagenes_en_vivo() {
        let dir = std::env::var("DBV_UEFN_PROJECT").map(PathBuf::from).unwrap();
        println!("{}", render(&check(&dir)));
    }

    #[test]
    fn captura_la_vista_del_editor_en_capturas() {
        let dir = temp("capture");
        let url = serve(|_| recorded_from("uefn-44.00", "call_tool.SceneCaptureToolset.CaptureActiveEditorView.4k.response.json"));
        let text = capture(&url, &dir).unwrap();
        assert!(text.contains("publish/capturas/editor-") && text.contains("not show the game"), "{text}");
        assert_eq!(check(&dir).captures.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

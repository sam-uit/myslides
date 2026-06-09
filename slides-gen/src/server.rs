// HTTP server for Cloud Run deployment.
//
// POST /new
//   Body (JSON): { "name": "nextday", "theme": "aqua", "title": "...", "author": "...", ... }
//   Response: application/zip containing the scaffolded project
//
// GET /health
//   Response: 200 OK  "ok"

use std::io::Write;

use anyhow::Result;
use axum::{
    body::Bytes,
    extract::Json,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;
use tower_http::cors::CorsLayer;
use zip::{write::FileOptions, ZipWriter};

use crate::{cli::ServeArgs, scaffold};

// ─── Request / Response types ─────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct NewRequest {
    /// Folder/prefix name inside the zip (default: "presentation")
    #[serde(default = "default_name")]
    pub name: String,

    #[serde(default = "default_theme")]
    pub theme: String,

    #[serde(default = "default_title")]
    pub title: String,

    #[serde(default)]
    pub author: String,

    #[serde(default)]
    pub date: String,

    #[serde(default)]
    pub institution: String,
}

fn default_name() -> String {
    "presentation".to_string()
}
fn default_theme() -> String {
    "aqua".to_string()
}
fn default_title() -> String {
    "New Presentation".to_string()
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: String,
}

// ─── Entry point ──────────────────────────────────────────────────────────────

pub async fn run(args: ServeArgs) -> Result<()> {
    let app = Router::new()
        .route("/health", get(health))
        .route("/new", post(new_handler))
        .layer(CorsLayer::permissive());

    let addr = format!("0.0.0.0:{}", args.port);
    println!("myslides server listening on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

async fn health() -> &'static str {
    "ok"
}

async fn new_handler(Json(req): Json<NewRequest>) -> Response {
    match build_zip(&req) {
        Ok(bytes) => {
            let filename = format!("{}.zip", req.name);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/zip".to_string()),
                    (
                        header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{}\"", filename),
                    ),
                ],
                bytes,
            )
                .into_response()
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

// ─── Zip builder ──────────────────────────────────────────────────────────────

fn build_zip(req: &NewRequest) -> Result<Bytes> {
    // Scaffold into a temp directory, then zip it.
    let tmp = TempDir::new()?;
    let project_dir = tmp.path().join(&req.name);
    std::fs::create_dir_all(&project_dir)?;

    scaffold::scaffold_into(
        &project_dir,
        &req.theme,
        &req.title,
        &req.author,
        &req.date,
        &req.institution,
    )?;

    // Walk the temp dir and build a zip in memory.
    let mut buf: Vec<u8> = Vec::new();
    {
        let mut zip = ZipWriter::new(std::io::Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o644);

        zip_dir(&project_dir, &req.name, &mut zip, options)?;
        zip.finish()?;
    }

    Ok(Bytes::from(buf))
}

fn zip_dir(
    src_dir: &std::path::Path,
    prefix: &str,
    zip: &mut ZipWriter<std::io::Cursor<&mut Vec<u8>>>,
    options: FileOptions,
) -> Result<()> {
    for entry in walkdir::WalkDir::new(src_dir).min_depth(1) {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(src_dir)?;
        let zip_path = format!("{}/{}", prefix, relative.display());

        if path.is_dir() {
            zip.add_directory(&zip_path, options)?;
        } else {
            zip.start_file(&zip_path, options)?;
            let data = std::fs::read(path)?;
            zip.write_all(&data)?;
        }
    }
    Ok(())
}

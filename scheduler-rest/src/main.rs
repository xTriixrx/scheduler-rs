use anyhow::{Context, Result};
use scheduler_core::conf::config::{read_config, ExtensionConfig};
use scheduler_core::db::yaml::reader::read_resources;
use scheduler_core::extensions::loader::{load_extensions, ExtensionEntry};
use scheduler_core::model::ConstraintContext;
use scheduler_rest::{router, AppState};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let config_path = resolve_config_path();
    let config_dir = config_path.parent().map(PathBuf::from);
    let config = read_config(&config_path)
        .with_context(|| format!("failed to load config from {}", config_path.display()))?;

    let resources_path = resolve_config_relative(config.resources_path(), config_dir.as_deref());
    let resources = read_resources(&resources_path)
        .with_context(|| format!("failed to load resources from {}", resources_path.display()))?;

    let extension_entries = config
        .extensions()
        .map(|entries| map_extension_entries(entries, config_dir.as_deref()))
        .unwrap_or_default();
    let extensions = load_extensions(&extension_entries)
        .context("failed to load extensions from config")?;
    extensions
        .validate_all(&resources.resources)
        .context("extension validation failed")?;

    let constraint_context = ConstraintContext::new(
        Vec::new(),
        resources.resource_types,
        resources.resources,
    );

    let app_state = AppState {
        context: Arc::new(constraint_context),
        extensions: Arc::new(extensions),
    };
    let app = router(app_state);
    let rest_port = config.rest_port();
    let listener = TcpListener::bind(("0.0.0.0", rest_port)).await?;
    println!("scheduler rest listening on {}", rest_port);
    axum::serve(listener, app).await?;
    Ok(())
}

fn resolve_config_path() -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--config" || arg == "-c" {
            let path = args
                .next()
                .expect("expected a path after --config/-c");
            return PathBuf::from(path);
        }
        if let Some(path) = arg.strip_prefix("--config=") {
            return PathBuf::from(path);
        }
    }

    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("config")
        .join("config.yaml")
}

fn resolve_config_relative(path: String, config_dir: Option<&std::path::Path>) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        return path;
    }
    match config_dir {
        Some(dir) => dir.join(path),
        None => path,
    }
}

fn map_extension_entries(
    entries: &[ExtensionConfig],
    config_dir: Option<&std::path::Path>,
) -> Vec<ExtensionEntry> {
    entries
        .iter()
        .map(|entry| ExtensionEntry {
            id: entry.id.clone(),
            path: resolve_config_relative(entry.path.clone(), config_dir),
            enabled: entry.enabled,
        })
        .collect()
}

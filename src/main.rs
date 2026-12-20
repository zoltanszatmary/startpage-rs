use std::net::SocketAddr;
use std::sync::Arc;

use axum::{Router, extract::State, response::IntoResponse, routing::get};
use clap::Parser;
use rshtml::View;
use sysinfo::Disks;
use tracing::Level;
use tracing_subscriber::EnvFilter;

/// A start page for your homelab.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Title shown in the page header and browser tab.
    #[arg(long, default_value = "Home Page")]
    title: String,

    /// Address and port the application binds to.
    #[arg(long, default_value = "0.0.0.0:3000")]
    bind: SocketAddr,

    /// Minimum log level (error, warn, info, debug, trace).
    ///
    /// Ignored when the RUST_LOG environment variable is set, which takes
    /// precedence and supports full per-module filter directives.
    #[arg(long, default_value_t = Level::INFO)]
    log_level: Level,
}

struct AppState {
    title: String,
}

#[derive(Debug, Clone)]
struct DiskInfo {
    name: String,
    file_system: String,
    mount_point: String,
    available: u64,
    total: u64,
}

impl DiskInfo {
    fn list() -> Result<Vec<Self>, sysinfo::Error> {
        let disks = Disks::new_with_refreshed_list()?;

        let mut disk_infos = vec![];
        for disk in &disks {
            disk_infos.push(Self {
                name: disk.name().to_str().unwrap_or("unknown").to_string(),
                file_system: disk.file_system().to_str().unwrap_or("unknown").to_string(),
                mount_point: disk.mount_point().to_str().unwrap_or("unknown").to_string(),
                available: disk.available_space(),
                total: disk.total_space(),
            });
        }

        Ok(disk_infos)
    }

    fn in_use(&self) -> f64 {
        (self.total - self.available) as f64 / self.total as f64
    }
}

#[derive(View)]
#[view()]
struct HomePage {
    title: String,
    disk_infos: Vec<DiskInfo>,
}

async fn index(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let disk_infos = match DiskInfo::list() {
        Ok(disk_infos) => disk_infos,
        Err(err) => {
            tracing::error!("failed to list disks: {err}");
            vec![]
        }
    };

    HomePage {
        title: state.title.clone(),
        disk_infos,
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new(cli.log_level.to_string())),
        )
        .init();

    let state = Arc::new(AppState { title: cli.title });

    let app = Router::new()
        .route("/", get(index))
        .with_state(state);

    let listener = match tokio::net::TcpListener::bind(cli.bind).await {
        Ok(listener) => listener,
        Err(err) => {
            tracing::error!("couldn't bind to address: {}", err);
            return;
        }
    };
    let addr = match listener.local_addr() {
        Ok(addr) => addr,
        Err(err) => {
            tracing::error!("couldn't retrieve listener address: {}", err);
            return;
        }
    };
    tracing::info!("listening on {addr}");

    // Serve never returns neither Ok nor Err.
    axum::serve(listener, app).await.unwrap();
}

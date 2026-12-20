use axum::{Router, response::IntoResponse, routing::get};
use rshtml::View;
use sysinfo::Disks;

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

async fn index() -> impl IntoResponse {
    HomePage {
        title: "Home Page".to_string(),
        disk_infos: DiskInfo::list().unwrap_or_else(|_| vec![]),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(index));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

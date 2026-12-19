use sysinfo::Disks;

fn main() {
    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for disk in &disks {
            println!(
                "{} {} ({}) -- {} / {} ({:>.2}%)",
                disk.name().to_str().unwrap_or("unknown"),
                disk.file_system().to_str().unwrap_or("unknown"),
                disk.mount_point().to_str().unwrap_or("unknown"),
                disk.total_space() - disk.available_space(),
                disk.total_space(),
                (disk.total_space() - disk.available_space()) as f64 * 100.0
                    / disk.total_space() as f64
            );
        }
    }
}

//! What the computer is busy with, the same way in every system.
use std::{path::Path, time::Duration};
use sysinfo::{Disks, System};

/// Processor and memory now.
pub struct Load {
    /// From 0 to 100.
    pub processor: f32,
    /// Bytes in use.
    pub used: u64,
    /// Bytes of memory.
    pub total: u64,
}

/// Measures for a moment, so it must not run on the thread of the interface.
pub fn read() -> Load {
    const MOMENT: Duration = Duration::from_millis(300);
    let mut system = System::new();
    system.refresh_cpu_usage();
    std::thread::sleep(MOMENT);
    system.refresh_cpu_usage();
    system.refresh_memory();
    Load { processor: system.global_cpu_usage(), used: system.used_memory(), total: system.total_memory() }
}

/// Free and total bytes of the disk that holds a folder.
pub fn storage(folder: &Path) -> Option<(u64, u64)> {
    let disks = Disks::new_with_refreshed_list();
    let holds = disks.iter().filter(|disk| folder.starts_with(disk.mount_point()));
    holds.max_by_key(|disk| disk.mount_point().as_os_str().len()).map(|disk| (disk.available_space(), disk.total_space()))
}

/// "12.4 GB".
pub fn bytes(count: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let (mut size, mut unit) = (count as f64, 0);
    while size >= 1000.0 && unit < UNITS.len() - 1 {
        size /= 1000.0;
        unit += 1;
    }
    if unit == 0 || size >= 100.0 { format!("{size:.0} {}", UNITS[unit]) } else { format!("{size:.1} {}", UNITS[unit]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_short() {
        assert_eq!([bytes(12), bytes(1_500), bytes(268_000_000), bytes(1_240_000_000)], ["12 B", "1.5 KB", "268 MB", "1.2 GB"]);
    }
}

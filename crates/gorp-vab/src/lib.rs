use anyhow::Result;
use std::path::Path;

mod partitions;
pub use partitions::{
    map_slot, map_whole, mount_one, mount_partitions, mount_point, mounted_partitions, release_one, release_partitions, super_bases, super_sizes,
    unmap_slot, unmap_whole, unmount_one, unmount_partitions, Mounted, Mounts, SlotMaps, Whole,
};

const METADATA: &str = "/metadata";

/// Mount /metadata writable, as while the recovery's settings are written,
/// or read-only again.
pub fn metadata_writable(writable: bool) -> Result<()> {
    gorp_block::mount::remount_writable(Path::new(METADATA), writable)
}

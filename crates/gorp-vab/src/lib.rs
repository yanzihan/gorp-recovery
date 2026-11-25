use anyhow::{anyhow, Result};
use std::path::Path;

mod partitions;
pub use partitions::{
    map_slot, map_whole, mount_one, mount_partitions, mount_point, mounted_partitions, release_one, release_partitions, slot_bases, slot_sizes,
    unmap_slot, unmap_whole, unmount_one, unmount_partitions, Mounted, Mounts, SlotMaps, Whole,
};

/// A slot of an A/B phone. Samsung's phones have one set of partitions and
/// no slots; they are read as A, whose partitions carry no suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    A,
    B,
}

impl Slot {
    pub fn suffix(self) -> &'static str {
        match self {
            Slot::A => "_a",
            Slot::B => "_b",
        }
    }

    pub fn letter(self) -> &'static str {
        match self {
            Slot::A => "A",
            Slot::B => "B",
        }
    }

    /// The slot's metadata copy in super.
    pub fn number(self) -> u32 {
        match self {
            Slot::A => 0,
            Slot::B => 1,
        }
    }

    pub fn from_suffix(s: &str) -> Option<Slot> {
        match s {
            "_a" => Some(Slot::A),
            "_b" => Some(Slot::B),
            _ => None,
        }
    }
}

/// The booted slot, or `None` on devices that are not A/B.
pub fn current_slot() -> Result<Option<Slot>> {
    match gorp_block::slot_suffix()? {
        None => Ok(None),
        Some(s) => Slot::from_suffix(&s).map(Some).ok_or_else(|| anyhow!("slot suffix {s:?}")),
    }
}

/// The slot to read or write: the booted one, and A where the phone has no
/// slots. Such a phone keeps one set of partitions, and reading it as A
/// names them as they are.
pub fn booted_slot() -> Result<Slot> {
    Ok(current_slot()?.unwrap_or(Slot::A))
}

/// The name `base`, which is a partition of `slot`, goes by on this phone:
/// with the slot's suffix where the phone has slots, and bare where it has
/// none, as a phone that is not A/B names them.
pub fn partition_name(base: &str, slot: Slot) -> Result<String> {
    Ok(match current_slot()? {
        Some(_) => format!("{base}{}", slot.suffix()),
        None => base.to_string(),
    })
}

const METADATA: &str = "/metadata";

/// Mount /metadata writable, as while the recovery's settings are written,
/// or read-only again.
pub fn metadata_writable(writable: bool) -> Result<()> {
    gorp_block::mount::remount_writable(Path::new(METADATA), writable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_round_trip() {
        assert_eq!(Slot::from_suffix("_a"), Some(Slot::A));
        assert_eq!(Slot::B.suffix(), "_b");
        assert_eq!(Slot::B.letter(), "B");
        assert_eq!((Slot::A.number(), Slot::B.number()), (0, 1));
        assert_eq!(Slot::from_suffix("_c"), None);
    }
}

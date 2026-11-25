//! Work on whole partitions on a thread of its own, one after another:
//! repairing or making afresh the filesystem of one partition, which the
//! filesystem page asks for.

use anyhow::{Context, Result};
use gorp_block::fsck::{self, Fixed};
use gorp_block::fstab::{self, Entry};
use gorp_block::{mount, probe};
use gorp_crypto::data;
use std::os::fd::RawFd;
use std::path::{Path, PathBuf};

pub enum Task {
    /// Check the whole of a filesystem and fix what is wrong.
    Repair(Part),
    /// Make a partition's filesystem afresh as this one.
    Remake(Part, String),
}

/// A partition the filesystem page works on.
pub enum Part {
    /// The data partition, reached through its decryption under the key
    /// the phone keeps for it.
    Data,
    /// A partition of the phone's table, by its entry.
    Entry(Entry),
}

/// How one partition ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Fixed(Fixed),
    Made,
    Failed(String),
}

pub enum Event {
    /// The partitions the work goes through, in order.
    Listed(Vec<String>),
    /// The partition at this index is under way.
    At(usize),
    /// The partition at this index ended this way, the program working on
    /// it having said what follows.
    Ended(usize, Item, String),
    /// Every partition has ended.
    Done,
}

pub struct Worker {
    /// The screen lets it go once the work has ended.
    worker: gorp_sys::worker::Worker<Event>,
}

impl Worker {
    pub fn start(task: Task) -> Result<Worker> {
        let worker = gorp_sys::worker::Worker::start("partitions", move |teller| {
            let mut tell = |event: Event| {
                teller.tell(event);
            };
            match task {
                Task::Repair(part) => repair(part, &mut tell),
                Task::Remake(part, filesystem) => remake(part, &filesystem, &mut tell),
            }
            tell(Event::Done);
        })?;
        Ok(Worker { worker })
    }

    /// Readable while events wait.
    pub fn fd(&self) -> RawFd {
        self.worker.fd()
    }

    /// The events since the last call.
    pub fn events(&self) -> Vec<Event> {
        self.worker.events()
    }
}

/// Why something failed, as the page shows it.
fn said(e: &anyhow::Error) -> String {
    format!("{e:#}")
}

/// Check the whole of the filesystem a partition holds, found as it is
/// reached, and fix what is wrong, telling what the program said. The data
/// partition is closed first and reached through a mapping of its own,
/// which goes again once the work is done; another partition is unmounted
/// for it and mounted again read-only after.
fn repair(part: Part, tell: &mut dyn FnMut(Event)) {
    tell(Event::Listed(vec![name(&part)]));
    tell(Event::At(0));
    let done = reach(&part, |device| {
        let filesystem = probe::filesystem(device)?.context("the partition holds no filesystem blkid knows")?;
        let (fixed, ran) = fsck::repair(device, &filesystem)?;
        Ok((Item::Fixed(fixed), ran.said))
    });
    let (item, words) = done.unwrap_or_else(|e| (Item::Failed(said(&e)), String::new()));
    tell(Event::Ended(0, item, words));
}

/// Make the partition afresh as `filesystem`, with nothing mounted from it.
fn remake(part: Part, filesystem: &str, tell: &mut dyn FnMut(Event)) {
    tell(Event::Listed(vec![name(&part)]));
    tell(Event::At(0));
    let made = match &part {
        Part::Entry(entry) if entry.mount_point == "/cache" => crate::wipe::remake_cache(entry, filesystem),
        Part::Entry(entry) => crate::wipe::remake(entry, filesystem),
        Part::Data => Err(anyhow::anyhow!("the data partition is made afresh as another filesystem by a factory reset")),
    };
    let item = match made {
        Ok(()) => Item::Made,
        Err(e) => Item::Failed(said(&e)),
    };
    tell(Event::Ended(0, item, String::new()));
}

/// The partition's name, as the pages list it.
fn name(part: &Part) -> String {
    match part {
        Part::Data => "data".into(),
        Part::Entry(entry) => entry.mount_point.trim_start_matches('/').to_string(),
    }
}

/// Do `work` with the device the partition's filesystem is reached through,
/// nothing mounted from it.
fn reach<T>(part: &Part, work: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    match part {
        Part::Data => {
            crate::wipe::release_data()?;
            let mapped = crate::decrypt::with_key_service(data::map_unmounted).map_err(anyhow::Error::msg)?;
            let done = work(&mapped);
            data::unmap()?;
            done
        }
        Part::Entry(entry) => {
            let at = Path::new(&entry.mount_point);
            let mounted = mount::is_mount_point(at)?;
            if mounted {
                mount::umount(at)?;
            }
            let device = PathBuf::from(fstab::device(entry)?);
            let done = work(&device);
            if mounted {
                mount::mount_ro(&device, at)?;
            }
            done
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gorp_block::erase;

    #[test]
    fn on_the_phone_a_partition_of_the_table_is_repaired_and_mounted_again_read_only() {
        let root = std::env::temp_dir().join(format!("gorp-partwork-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let at = root.join("mnt");
        std::fs::create_dir_all(&at).unwrap();
        let image = root.join("part.img");
        std::fs::File::create(&image).unwrap().set_len(128 << 20).unwrap();
        let out = std::process::Command::new("/system/bin/losetup").args(["-f", "--show"]).arg(&image).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let device = String::from_utf8(out.stdout).unwrap().trim().to_string();
        // Held open throughout, so nothing lets the device go before the
        // test does.
        let held = std::fs::File::open(&device).unwrap();
        erase::make(Path::new(&device), "f2fs", &[], false).unwrap();
        mount::mount_ro(Path::new(&device), &at).unwrap();
        let mount_point = at.to_string_lossy().into_owned();
        let entry = Entry {
            device: device.clone(),
            mount_point: mount_point.clone(),
            filesystem: "f2fs".into(),
            options: Vec::new(),
            extras: Vec::new(),
        };

        let mut told = Vec::new();
        repair(Part::Entry(entry), &mut |event| told.push(event));

        let [Event::Listed(names), Event::At(0), Event::Ended(0, item, said)] = &told[..] else {
            panic!("told {} events", told.len())
        };
        assert_eq!(names, &[mount_point.trim_start_matches('/').to_string()]);
        assert_eq!(item, &Item::Fixed(Fixed::Clean), "{said}");
        assert!(mount::is_mount_point(&at).unwrap(), "mounted again");
        let written = std::fs::write(at.join("note"), b"x").unwrap_err();
        assert_eq!(written.raw_os_error(), Some(libc::EROFS), "read-only");
        mount::umount(&at).unwrap();
        drop(held);
        let detached = std::process::Command::new("/system/bin/losetup").args(["-d", &device]).status().unwrap();
        assert!(detached.success(), "let {device} go");
        std::fs::remove_dir_all(&root).unwrap();
    }
}

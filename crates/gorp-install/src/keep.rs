//! Keeping this recovery in the recovery partition an install writes
//! over: this recovery as its partition holds it, what the partition held
//! before the install, and whether it gets it back after.

use crate::image;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

const PARTITION: &str = "recovery";

/// What the recovery partition holds: a digest of all of it, and whether
/// that is GORP, any build of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub digest: [u8; 32],
    pub gorp: bool,
}

/// This recovery, held from the recovery partition before an install.
pub struct Kept {
    dir: PathBuf,
    image: Vec<u8>,
    own: [u8; 32],
}

impl Kept {
    /// Hold this recovery from the recovery partition among the links in
    /// `dir`, before an install; none when the partition does not hold
    /// GORP, as when it was started without being flashed.
    pub fn hold(dir: &Path) -> Result<Option<Kept>> {
        let (held, image) = read(&image::device(dir, PARTITION))?;
        Ok(held.gorp.then(|| Kept { dir: dir.to_path_buf(), image, own: held.digest }))
    }

    /// Whether this recovery goes back into the partition, by what it
    /// holds once the install is done: it does unless the partition holds
    /// this build already.
    pub fn wanted(&self) -> Result<bool> {
        let (after, _) = read(&image::device(&self.dir, PARTITION))?;
        Ok(after.digest != self.own)
    }

    /// Write this recovery into the recovery partition and read it back;
    /// `progress` hears the bytes so far, of all.
    pub fn write(&self, progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
        let device = image::device(&self.dir, PARTITION);
        image::flash(&mut Cursor::new(&self.image), self.image.len() as u64, std::slice::from_ref(&device), progress)
    }
}

/// What the partition at `path` holds, read past any pages cached of it,
/// and all of it.
fn read(path: &Path) -> Result<(Held, Vec<u8>)> {
    let mut file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    image::drop_cache(&file).with_context(|| format!("drop the cached pages of {}", path.display()))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).with_context(|| format!("read {}", path.display()))?;
    let gorp = image::is_gorp(&mut Cursor::new(&bytes)).with_context(|| format!("look into {}", path.display()))?;
    Ok((Held { digest: Sha256::digest(&bytes).into(), gorp }, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::samples::recovery;

    #[test]
    fn this_recovery_goes_back_where_an_install_wrote_over_it() {
        let dir = tempfile::tempdir().unwrap();
        let (gorp, stock) = (recovery(true), recovery(false));
        let size = gorp.len().max(stock.len()) + 4096;
        let partition = dir.path().join("recovery");
        let mut bytes = gorp.clone();
        bytes.resize(size, 0);
        std::fs::write(&partition, &bytes).unwrap();
        let kept = Kept::hold(dir.path()).unwrap().expect("the recovery partition holds GORP");
        assert!(!kept.wanted().unwrap(), "nothing written over");
        // A package puts the stock recovery in the partition.
        let mut written = stock.clone();
        written.resize(size, 0);
        std::fs::write(&partition, &written).unwrap();
        assert!(kept.wanted().unwrap(), "the install wrote over it");
        let mut told = Vec::new();
        kept.write(&mut |done, total| told.push((done, total))).unwrap();
        assert_eq!(told.last(), Some(&(2 * size as u64, 2 * size as u64)), "written and read back");
        assert_eq!(std::fs::read(&partition).unwrap(), bytes);
        assert!(!kept.wanted().unwrap());
    }

    #[test]
    fn nothing_is_kept_when_this_recovery_was_started_without_being_flashed() {
        let dir = tempfile::tempdir().unwrap();
        let mut stock = recovery(false);
        stock.resize(1 << 20, 0);
        std::fs::write(dir.path().join("recovery"), &stock).unwrap();
        assert!(Kept::hold(dir.path()).unwrap().is_none());
        let erased = tempfile::tempdir().unwrap();
        std::fs::write(erased.path().join("recovery"), vec![0u8; 1 << 20]).unwrap();
        assert!(Kept::hold(erased.path()).unwrap().is_none(), "an erased partition");
    }
}

//! What the recovery service keeps for itself stays in its own folder,
//! where install scripts that empty /tmp leave it.

use std::path::Path;

#[test]
fn the_logs_the_recovery_saves_are_in_its_own_folder() {
    for log in [gorp_sys::LOG, gorp_install::ENGINE_LOG, gorp_install::SCRIPT_LOG] {
        assert!(Path::new(log).starts_with(gorp_sys::RUN), "{log}");
    }
    assert!(!Path::new(gorp_sys::RUN).starts_with("/tmp"));
}

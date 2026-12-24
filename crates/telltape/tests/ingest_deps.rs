//! A missing Python dependency must say what to install, not just
//! dump an import traceback. `-S` leaves site-packages off the
//! path, so the ingest's imports fail whatever this machine has.

use std::process::Command;

#[test]
fn missing_python_deps_name_the_requirements_file() {
    let ingest = format!("{}/ingest/ingest.py", env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args(["-S", "-E", &ingest, "--source", "staged"])
        .output()
        .expect("python3 runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(err.contains("missing Python dependency"), "{err}");
    assert!(err.contains("pip install -r"), "{err}");
    assert!(err.contains("requirements.txt"), "{err}");
}

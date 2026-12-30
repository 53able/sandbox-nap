//! ソケットのパスが長すぎる場合の CLI の挙動(実機不要)。

use std::path::Path;
use std::process::{Command, Output};

fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sandbox-nap"))
        .args(args)
        .env_clear()
        // 検証が効かなくなっても、実機の `container` は呼ばせない。
        .env("PATH", "")
        .env("ASB_HOME", home)
        .output()
        .unwrap()
}

#[test]
fn too_long_socket_path_fails_before_creating_files() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("h".repeat(100));
    std::fs::create_dir(&home).unwrap();

    for args in [&["daemon"][..], &["ls"][..]] {
        let o = run(&home, args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {err}");
        assert!(err.contains("socket path is too long"), "{args:?}: {err}");
        assert!(err.contains("ASB_SOCKET"), "{args:?}: {err}");
        assert!(!err.contains("sandbox-nap daemon`"), "{args:?}: {err}");
    }
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0, "no db or lock file");
}

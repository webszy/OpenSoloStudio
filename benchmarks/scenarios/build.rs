// Build the public WebKit/Network offline control in the disposable workspace.
use std::{env, path::PathBuf, process::Command};

fn main() {
    let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("offline.o");
    let status = Command::new("xcrun")
        .args([
            "--sdk",
            "macosx",
            "clang",
            "-fobjc-arc",
            "-c",
            "src/shell/bench/offline.m",
            "-o",
        ])
        .arg(&object)
        .status()
        .expect("Xcode clang");
    assert!(status.success(), "could not compile WebKit control");
    println!("cargo:rerun-if-changed=src/shell/bench/offline.m");
    println!("cargo:rustc-link-arg={}", object.display());
    println!("cargo:rustc-link-lib=framework=Network");
}

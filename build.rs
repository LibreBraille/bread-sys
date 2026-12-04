//! Link against `libbread-app.so`. The device's copy comes with the bread-app-runtime package, so
//! by default this builds a link-only stub that exports the SDK's functions (from `src/lib.rs`)
//! with the same SONAME: the crate builds with no bread-sdk checkout and no device files.
//! Set BREAD_APP_LIB_DIR to link a real build instead (a bread-sdk checkout's `dist`).
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-env-changed=BREAD_APP_LIB_DIR");
    // The runtime package installs the library here; this crate's own examples find it there.
    println!("cargo:rustc-link-arg-examples=-Wl,--enable-new-dtags,-rpath,/opt/lib/bread-app-runtime");
    println!("cargo:rustc-link-lib=dylib=bread-app");
    if let Ok(dir) = env::var("BREAD_APP_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let bindings = fs::read_to_string("src/lib.rs").unwrap();
    let names: Vec<&str> = bindings.lines()
        .filter_map(|l| l.trim().strip_prefix("pub fn "))
        .filter_map(|l| l.split('(').next())
        .collect();
    assert!(names.len() > 50, "no SDK functions found in src/lib.rs");
    let stub = out.join("bread-app-stub.c");
    fs::write(&stub, names.iter().map(|n| format!("void {n}(void) {{ __builtin_trap(); }}\n")).collect::<String>()).unwrap();
    // The target's C compiler, as cargo-zigbuild (CC_<target>) or a cross setup provides it.
    let target = env::var("TARGET").unwrap();
    let cc = env::var(format!("CC_{}", target.replace('-', "_")))
        .or_else(|_| env::var("TARGET_CC")).or_else(|_| env::var("CC")).unwrap_or_else(|_| "cc".into());
    let lib = out.join("libbread-app.so");
    let status = Command::new("sh").arg("-c")
        .arg(format!("{cc} -shared -nostdlib -fPIC -fno-exceptions -fno-unwind-tables -fno-asynchronous-unwind-tables -Wl,-soname,libbread-app.so -o {} {}", lib.display(), stub.display()))
        .status().expect("run the target C compiler");
    assert!(status.success(), "building the libbread-app.so link stub failed");
    println!("cargo:rustc-link-search=native={}", out.display());
}

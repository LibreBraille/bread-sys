# bread-sys

Raw Rust bindings to the **Bread SDK**: the C API (`app.h`, SDK ABI 2) that apps on HumanWare
braille readers use through `libbread-app.so`, from Cellshock's `bread-app-runtime` package. Readers
supported: NLS eReader 3.1.0 and Braille Reader 2.6.0.

These are one-to-one with `app.h`: native widget lists, the screen stack and dialogs, custom
surface screens, speech, events, the firmware's document editor (`bread_app_doc*`), the stock
editors' file picker and file helpers (`bread_app_pick_file`, `bread_app_storage` and the
others), device facts and encodings, and the firmware's message ids (`BREAD_TEXT_*`, as `&CStr`).
They cover app.h as of bread-app-runtime 0.4-4; each addition since 0.3 names the version that
brought it, and an app that calls one depends on that version. The
safe layers come in separate crates: `bread-app` (the app and its event loop) and `bread-ui`
(screens).

## Building for the reader

The readers run glibc 2.26, armv7 hard-float, on a Cortex-A5 whose FPU is VFPv4-D16: no NEON,
and only registers d0-d15. Build with [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild),
which links against exactly that glibc, on nightly, so that std is built for that FPU too:

```sh
rustup toolchain install nightly --component rust-src
# plus Zig (https://ziglang.org/download/) on PATH, and: cargo install --locked cargo-zigbuild
CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUSTFLAGS="-C target-feature=-neon,-d32,+vfp4d16" \
  cargo +nightly zigbuild -Z build-std=std,panic_abort --release \
  --target armv7-unknown-linux-gnueabihf.2.26 --example hello
```

Rust's armv7 target, and its prebuilt std, use d16-d31 (std's u64-to-f64 conversion does, for
one), and on the reader those instructions stop the program with SIGILL; so std is built again
with them turned off. Leave out `-C target-cpu`: cargo-zigbuild passes it to Zig as
`-mcpu=cortex_a5`, which brings NEON into the memcpy and unwinder Zig links in. bread-app's
`cargo bread build` builds this way, and refuses a program that still uses NEON or d16-d31; a breadpkg recipe packages what it builds.

The `.2.26` matters. Linked against a newer glibc, a program asks for newer symbol versions (for
example `pthread_create@GLIBC_2.34`, from glibc's 2.34 merge of `libpthread` into `libc`), builds
fine, and then the reader's dynamic loader refuses to start it. musl is not an option: the app
loads the firmware's glibc libraries through `libbread-app.so`.

Nothing else is needed: by default the build script links against a stub of `libbread-app.so`
(the SDK's functions, the same SONAME, trapping bodies), so no Cellshock checkout or device files
are inputs. Set `BREAD_APP_LIB_DIR` to link a real build instead, for example Cellshock's
`dist/payload`.

## What an app needs

- **Find the runtime on the reader.** The package installs `libbread-app.so` in
  `/opt/lib/bread-app-runtime`; link your binary with that run path, for example in its
  `build.rs`:

  ```rust
  println!("cargo:rustc-link-arg-bins=-Wl,--enable-new-dtags,-rpath,/opt/lib/bread-app-runtime");
  ```

  (This crate sets it for its own example.)
- **Check the ABI** before opening: `bread_app_abi_version()` must equal `BREAD_APP_ABI_VERSION`.
- **Stay on one thread** for every `bread_app_*` call: the one that opened the app. The runtime
  checks it.
- **Install like Cellshock's apps**: an opkg package whose install script registers the app with
  the firmware (a D-Bus `allow own` policy for its service name, a launcher and menu config, and a
  menu entry in `/opt/etc/bread-menu/apps.d`), as Package Manager and Braille Shell do. Start it
  through `/opt/bin/bread-app-run`.

The example, `examples/hello.rs`, is a widget app with two rows; `--sdk-abi` and `--probe` check
the SDK and firmware without opening a UI.

## Layout

The structs mirror `app.h` field for field. Building for ARM checks their sizes and offsets
against the reader's 32-bit layout at compile time, so a change to the C headers that is not
mirrored here fails the build.

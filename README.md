# bread-sys

Raw Rust bindings to the **Bread SDK**: the C API (`app.h`, SDK ABI 2) that apps on HumanWare
braille readers use through `libbread-app.so`, from Cellshock's `bread-app-runtime` package. Readers
supported: NLS eReader 3.1.0 and Braille Reader 2.6.0.

These are one-to-one with `app.h`: native widget lists, the screen stack and dialogs, custom
surface screens, speech, events, and the firmware's message ids (`BREAD_TEXT_*`, as `&CStr`). The
safe layers come in separate crates: `bread-app` (the app and its event loop) and `bread-ui`
(screens).

## Building for the reader

The readers run glibc 2.26, armv7 hard-float. Build with
[cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild), which links against exactly that
glibc:

```sh
rustup target add armv7-unknown-linux-gnueabihf
# plus Zig (https://ziglang.org/download/) on PATH, and: cargo install --locked cargo-zigbuild
cargo zigbuild --release --target armv7-unknown-linux-gnueabihf.2.26 --example hello
```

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

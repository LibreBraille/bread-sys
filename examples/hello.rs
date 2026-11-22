//! A widget app: a root list with "hello from rust" and "close", until close is activated or Exit
//! leaves it. Arguments: app name, activity and D-Bus service name (the firmware menu passes the
//! activity it registered); `--sdk-abi` prints the loaded SDK ABI and `--probe` checks the firmware.
use bread_sys::*;
use std::ffi::{CStr, CString};

fn error() -> String { unsafe { CStr::from_ptr(bread_app_error()).to_string_lossy().into_owned() } }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--sdk-abi") => { println!("{}", unsafe { bread_app_abi_version() }); return; }
        Some("--probe") => std::process::exit(if unsafe { bread_app_probe() } != 0 { 0 } else { 3 }),
        _ => {}
    }
    if unsafe { bread_app_abi_version() } != BREAD_APP_ABI_VERSION { eprintln!("hello: unsupported SDK ABI"); std::process::exit(3); }
    let name = CString::new(args.get(1).cloned().unwrap_or("com.humanware.app.terminal".into())).unwrap();
    let activity = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(1);
    let service = CString::new(args.get(3).cloned().unwrap_or("com.humanware.app.terminal".into())).unwrap();
    let cells = unsafe { bread_app_cells() };
    let options = BreadAppOptions { name: name.as_ptr(), service_name: service.as_ptr(), activity,
        width: if cells > 0 { cells as usize } else { 20 }, flags: BREAD_APP_WIDGETS };
    let app = unsafe { bread_app_open(&options) };
    if app.is_null() { eprintln!("hello: {}", error()); std::process::exit(3); }
    let rows = [BrtRow { id: 1, label: c"hello from rust".as_ptr() }, BrtRow { id: 2, label: BREAD_TEXT_CLOSE.as_ptr() }];
    if unsafe { bread_app_rows(app, 0, rows.as_ptr(), rows.len()) } < 0 { eprintln!("hello: {}", error()); }
    eprintln!("hello: ready");
    let mut input = BrtInput::default();
    'run: loop {
        if unsafe { bread_app_poll(app, 100, &mut input) } < 0 { eprintln!("hello: {}", error()); break; }
        let mut event = BreadEvent::default();
        while unsafe { bread_app_event(app, &mut event) } == 1 {
            eprintln!("hello: event {} screen {} row {}", event.kind, event.screen, event.row);
            match (event.kind, event.row) {
                (BREAD_EVENT_ACTIVATED, 2) => { unsafe { bread_app_home(app); } break 'run; }
                (BREAD_EVENT_BACK, _) => break 'run,
                _ => {}
            }
        }
    }
    for _ in 0..200 {   // the firmware finishes the Home handshake while the app keeps polling
        if unsafe { bread_app_close(app) } == 0 { return; }
        unsafe { bread_app_poll(app, 10, &mut input); }
    }
}

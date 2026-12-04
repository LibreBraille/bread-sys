//! Raw bindings to the Bread SDK (`app.h` in bread-sdk's `bread-app-runtime`), the C API that
//! apps on HumanWare braille readers (NLS eReader 3.1, Braille Reader 2.6) use through
//! `libbread-app.so`. Every declaration mirrors `app.h` (SDK ABI 2); higher-level crates
//! (`bread-app`, `bread-ui`) build on these.
//!
//! Nothing here is safe to call off the thread that opened the app: the runtime checks it.
#![no_std]
#![allow(non_camel_case_types)]

use core::ffi::{c_char, c_int, c_long, c_short, c_uint, c_ulong, CStr};

/// The SDK ABI these bindings describe; compare with [`bread_app_abi_version`] before opening.
pub const BREAD_APP_ABI_VERSION: c_uint = 2;

// ---- runtime types app.h uses (native_runtime.h) --------------------------------------------

/// A list row: its id (reported back on activation) and label.
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BrtRow { pub id: u32, pub label: *const c_char }

/// The runtime's focus state ([`bread_app_state`]).
#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct BrtState {
    pub generation: u64, pub focused: c_int, pub root_current: c_int,
    pub native_depth: c_uint, pub focus_transition: c_uint, pub focus_epoch: u64,
    /// The current container is a surface (the root in surface mode, or a pushed surface).
    pub surface_current: c_int,
    /// The current container's id, or [`BRT_NO_PARENT`] when it is not one of the app's.
    pub current: u32,
}

/// A surface's input ([`bread_app_poll`]).
#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct BrtInput {
    pub kind: BrtInputKind, pub command: BrtCommand,
    pub type_: u8, pub state: u8, pub aux: u8, pub source: u8,
    /// ROUTE: a zero-based cell; TEXT: a character; COMMAND: raw key metadata.
    pub value: u32, pub generation: u64, pub focus_epoch: u64,
}

pub type BrtSurfaceFlags = c_uint;
pub const BRT_CAN_BACK: BrtSurfaceFlags = 1;
pub const BRT_DISMISS_ANY: BrtSurfaceFlags = 2;
pub const BRT_RAW_TERMINAL: BrtSurfaceFlags = 4;
pub const BRT_EDITING: BrtSurfaceFlags = 8;
/// Typed cells arrive untranslated, as TEXT U+2800 plus the dots, to back-translate with
/// [`bread_app_backtranslate_cells`] (bread-app-runtime 0.3-5).
pub const BRT_RAW_CELLS: BrtSurfaceFlags = 16;
/// With [`BRT_EDITING`], the firmware's editing keys arrive as RAW inputs to name with
/// [`bread_app_input_command`] (bread-app-runtime 0.3-5).
pub const BRT_EDIT_KEYS: BrtSurfaceFlags = 32;
/// More than 128 unread keys drops them and reports a state change instead of failing every later
/// poll (bread-app-runtime 0.3-5).
pub const BRT_RECOVER_OVERFLOW: BrtSurfaceFlags = 64;

/// `struct pollfd`, for [`bread_app_poll_fds`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollFd { pub fd: c_int, pub events: c_short, pub revents: c_short }

pub type BrtInputKind = c_int;
pub const BRT_INPUT_COMMAND: BrtInputKind = 1;
pub const BRT_INPUT_TEXT: BrtInputKind = 2;
pub const BRT_INPUT_RAW: BrtInputKind = 3;
pub const BRT_INPUT_STATE: BrtInputKind = 4;
pub const BRT_INPUT_ROUTE: BrtInputKind = 5;

pub type BrtCommand = c_int;
pub const BRT_COMMAND_NONE: BrtCommand = 0;
pub const BRT_COMMAND_PREVIOUS: BrtCommand = 1;
pub const BRT_COMMAND_NEXT: BrtCommand = 2;
pub const BRT_COMMAND_FIRST: BrtCommand = 3;
pub const BRT_COMMAND_LAST: BrtCommand = 4;
pub const BRT_COMMAND_SELECT: BrtCommand = 5;
pub const BRT_COMMAND_BACK: BrtCommand = 6;
pub const BRT_COMMAND_PAN_LEFT: BrtCommand = 7;
pub const BRT_COMMAND_PAN_RIGHT: BrtCommand = 8;
pub const BRT_COMMAND_DISMISS: BrtCommand = 9;
pub const BRT_COMMAND_BACKSPACE: BrtCommand = 10;
pub const BRT_COMMAND_DELETE: BrtCommand = 11;
pub const BRT_COMMAND_TAB: BrtCommand = 12;

pub const BRT_NO_PARENT: u32 = u32::MAX;
pub const BRT_WAIT_PERCENT: c_uint = 1;
pub const BRT_WAIT_STEP: c_uint = 2;
pub const BRT_TOAST_FLUSH: c_uint = 1;
pub const BRT_TOAST_LOG: c_uint = 2;
/// No speech echo of typing or the value (braille still shows it).
pub const BRT_TEXT_SILENT: c_uint = 1;
/// The firmware refuses to commit anything but digits 0-9.
pub const BRT_TEXT_NUMERIC: c_uint = 2;
pub const BRT_TEXT_COMPUTER_BRAILLE: c_uint = 4;
pub const BRT_TEXT_UNCONTRACTED: c_uint = 8;
pub const BRT_TEXT_CONTRACTED: c_uint = 16;
/// A status row speaks and shows only what changed (3.1 only).
pub const BRT_STATUS_DIFF: c_uint = 1;

// ---- app.h ---------------------------------------------------------------------------------

#[repr(C)] pub struct BreadApp { _private: [u8; 0] }

/// The root screen (0) is a list of native rows and widgets instead of the braille surface.
pub const BREAD_APP_WIDGETS: c_uint = 1;
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BreadAppOptions {
    pub name: *const c_char, pub service_name: *const c_char,
    pub activity: c_int, pub width: usize, pub flags: c_uint,
}

/// One line of a surface (see `app.h`).
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BreadAppFrame {
    pub text: *const c_char, pub speech_text: *const c_char, pub computer: c_int,
    pub pan: usize, pub context: c_ulong,
    pub cursor: usize, pub cursor_visible: c_int,
    /// Null, or one byte per display cell: dots added after translation and panning.
    pub dots: *const u8,
}

/// Exit is reported as [`BREAD_EVENT_BACK`] for the app to decide, instead of closing the screen.
pub const BREAD_SCREEN_MANUAL_BACK: c_uint = 1;

pub type BreadEventKind = c_int;
pub const BREAD_EVENT_ACTIVATED: BreadEventKind = 1;
pub const BREAD_EVENT_BACK: BreadEventKind = 2;
pub const BREAD_EVENT_CLOSED: BreadEventKind = 3;
pub const BREAD_EVENT_ANSWERED: BreadEventKind = 4;
pub const BREAD_EVENT_FOCUSED: BreadEventKind = 5;
pub const BREAD_EVENT_MENU: BreadEventKind = 6;
pub const BREAD_EVENT_KEY: BreadEventKind = 7;
pub const BREAD_EVENT_SYSTEM: BreadEventKind = 8;
/// A document's unsaved state changed: value 1 changed, 0 clean (bread-app-runtime 0.4-1).
pub const BREAD_EVENT_CHANGED: BreadEventKind = 9;
/// A document's cursor after a key moved it, in code points; the latest kept (bread-app-runtime 0.4-1).
pub const BREAD_EVENT_CURSOR: BreadEventKind = 10;
/// A file picker renamed or deleted a file ([`bread_app_file_change`]), with [`BREAD_FILE_RENAMED`] or
/// [`BREAD_FILE_DELETED`] as row (bread-app-runtime 0.4-2).
pub const BREAD_EVENT_FILE: BreadEventKind = 11;
pub const BRT_KEYS_UNHANDLED: c_uint = 1;
pub const BRT_SYSTEM_MESSAGE: c_int = 1;
pub const BRT_SYSTEM_QUESTION: c_int = 2;
pub const BRT_SYSTEM_FLUSH: c_uint = 1;
pub const BRT_SYSTEM_LOG: c_uint = 2;
pub const BRT_SYSTEM_FORCED: c_uint = 4;

/// A system dialog from the notification centre ([`bread_app_system`]); unused texts are null.
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BrtSystemDialog {
    pub text: *const c_char, pub option1: *const c_char, pub option2: *const c_char,
    pub title: *const c_char, pub extra: *const c_char, pub feedback: c_int, pub priority: c_int, pub flags: c_uint,
}
/// A translated line with its text positions ([`bread_app_braille`], bread-app-runtime 0.3-6).
#[repr(C)] pub struct BreadBraille { _private: [u8; 0] }
/// [`bread_app_braille`] translates to computer braille instead of the display's table.
pub const BREAD_BRAILLE_COMPUTER: c_uint = 1;

/// The first of the screen ids reserved for the file picker's own screens (through 0xFFFFFFFE,
/// bread-app-runtime 0.4-2): every call that creates a screen refuses them.
pub const BREAD_PICKER_SCREENS: u32 = 0xFFFF_FF00;

// ---- file helpers and the file picker (bread-app-runtime 0.4-2) ----------------------------

/// [`bread_app_file_name`]'s verdicts.
pub const BREAD_NAME_OK: c_int = 0;
pub const BREAD_NAME_EMPTY: c_int = 1;
pub const BREAD_NAME_INVALID_CHARACTER: c_int = 2;
pub const BREAD_NAME_INVALID: c_int = 3;
/// The shared file manager sort orders ([`bread_app_file_sort`]).
pub const BREAD_SORT_NAME: c_int = 0;
pub const BREAD_SORT_SIZE: c_int = 1;
pub const BREAD_SORT_DATE: c_int = 2;
pub const BREAD_SORT_TYPE: c_int = 3;
/// [`BreadPicked::flags`] and [`bread_app_storage`]'s flags.
pub const BREAD_PICKED_EXISTS: c_uint = 1;
pub const BREAD_PICKED_OVERWRITE: c_uint = 2;
pub const BREAD_PICKED_REMOVABLE: c_uint = 4;
pub const BREAD_PICKED_READ_ONLY: c_uint = 8;
/// [`BreadPick::mode`].
pub const BREAD_PICK_OPEN: c_uint = 0;
pub const BREAD_PICK_FOLDER: c_uint = 1;
pub const BREAD_PICK_SAVE: c_uint = 2;
/// [`BreadPick::flags`].
pub const BREAD_PICK_MANAGE: c_uint = 1;
pub const BREAD_PICK_ENCODING: c_uint = 2;
pub const BREAD_PICK_BRAILLE: c_uint = 4;
/// A file picker request ([`bread_app_pick_file`]); unused strings are null. Set `size` to
/// `size_of::<BreadPick>()`.
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BreadPick {
    pub size: usize, pub mode: c_uint, pub flags: c_uint,
    pub start: *const c_char, pub select: *const c_char, pub folder: *const c_char,
    pub name: *const c_char, pub extension: *const c_char,
    /// Null-terminated extensions without the dot, or null for every file.
    pub filter: *const *const c_char,
    pub encoding: *const c_char,
}
/// A picker's answer ([`bread_app_picked`]). Set `size` to `size_of::<BreadPicked>()`.
#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct BreadPicked { pub size: usize, pub flags: c_uint, pub sort: c_uint, pub file_size: i64, pub modified: i64 }
/// [`bread_app_picked_text`]'s `what`.
pub const BREAD_PICKED_FOLDER: c_int = 1;
pub const BREAD_PICKED_NAME: c_int = 2;
pub const BREAD_PICKED_ENCODING: c_int = 3;
/// [`bread_app_file_change`]'s results.
pub const BREAD_FILE_RENAMED: c_int = 1;
pub const BREAD_FILE_DELETED: c_int = 2;

// ---- documents (bread-app-runtime 0.4-1) ---------------------------------------------------

/// [`bread_app_doc`]'s flags.
pub const BREAD_DOC_READ_ONLY: c_uint = 1;
pub const BREAD_DOC_BRAILLE: c_uint = 2;
pub const BREAD_DOC_COMPUTER: c_uint = 4;
pub const BREAD_DOC_CONFIRM_DELETE: c_uint = 8;
pub const BREAD_DOC_BRACKETS: c_uint = 16;
/// [`bread_app_doc_command`]'s commands.
pub const BREAD_DOC_FIND: c_int = 1;
pub const BREAD_DOC_FIND_NEXT: c_int = 2;
pub const BREAD_DOC_FIND_PREVIOUS: c_int = 3;
pub const BREAD_DOC_REPLACE: c_int = 4;
pub const BREAD_DOC_COPY: c_int = 5;
pub const BREAD_DOC_CUT: c_int = 6;
pub const BREAD_DOC_PASTE: c_int = 7;
pub const BREAD_DOC_SELECT_ALL: c_int = 8;
pub const BREAD_DOC_MARK: c_int = 9;
pub const BREAD_DOC_CANCEL_SELECTION: c_int = 10;
pub const BREAD_DOC_INSERT_DATE: c_int = 11;
pub const BREAD_DOC_INSERT_TIME: c_int = 12;
/// A document's state ([`bread_app_doc_state`]), positions in code points. Set `size` to
/// `size_of::<BreadDocState>()`.
#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct BreadDocState {
    pub size: usize,
    pub length: usize, pub cursor: usize, pub selection_start: usize, pub selection_end: usize,
    pub display_start: usize, pub display_end: usize,
    pub changed: c_int, pub read_only: c_int,
    /// The text set had Windows line endings.
    pub crlf: c_int,
}
/// A firmware bookmark, 1..98, at a position in code points.
#[repr(C)] #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BreadBookmark { pub number: c_int, pub position: usize }

// ---- device facts and encodings (bread-app-runtime 0.4-3) ----------------------------------

/// What the firmware reports about the device ([`bread_app_device`]); the strings are
/// NUL-terminated. Set `size` to `size_of::<BreadDevice>()`.
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BreadDevice {
    pub size: usize,
    /// The EEPROM model id: 5 is the NLS eReader (see `app.h`), 0 one not in the list.
    pub model: c_int,
    pub name: [c_char; 16], pub language: [c_char; 16], pub product: [c_char; 32], pub version: [c_char; 32],
}
/// An encoding the firmware offers ([`bread_app_encodings`]): its name and its label in the device's
/// language.
#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct BreadEncoding { pub value: *const c_char, pub label: *const c_char }

#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct BreadEvent { pub kind: BreadEventKind, pub screen: u32, pub row: u32, pub value: i32 }

// Firmware message ids, translated into the device's language wherever the firmware shows a label
// (generated from app.h).
/// "ok"
pub const BREAD_TEXT_OK: &CStr = c"Mess_Confirm";
/// "cancel"
pub const BREAD_TEXT_CANCEL: &CStr = c"Mess_Cancel";
/// "yes"
pub const BREAD_TEXT_YES: &CStr = c"Mess_Yes";
/// "no"
pub const BREAD_TEXT_NO: &CStr = c"Mess_No";
/// "accept"
pub const BREAD_TEXT_ACCEPT: &CStr = c"Mess_Accept";
/// "on"
pub const BREAD_TEXT_ON: &CStr = c"Mess_On";
/// "off"
pub const BREAD_TEXT_OFF: &CStr = c"Mess_Off";
/// "enabled"
pub const BREAD_TEXT_ENABLED: &CStr = c"Mess_Enabled";
/// "disabled"
pub const BREAD_TEXT_DISABLED: &CStr = c"Mess_Disabled";
/// "selected"
pub const BREAD_TEXT_SELECTED: &CStr = c"Mess_Selected";
/// "default"
pub const BREAD_TEXT_DEFAULT: &CStr = c"Mess_Default";
/// "all"
pub const BREAD_TEXT_ALL: &CStr = c"Mess_All";
/// "none"
pub const BREAD_TEXT_NONE: &CStr = c"Mess_None";
/// "always"
pub const BREAD_TEXT_ALWAYS: &CStr = c"Mess_Always";
/// "never"
pub const BREAD_TEXT_NEVER: &CStr = c"Mess_Never";
/// "empty"
pub const BREAD_TEXT_EMPTY: &CStr = c"Mess_Empty";
/// "unknown"
pub const BREAD_TEXT_UNKNOWN: &CStr = c"Mess_Unknown";
/// "save"
pub const BREAD_TEXT_SAVE: &CStr = c"Mess_Save";
/// "delete"
pub const BREAD_TEXT_DELETE: &CStr = c"Mess_Delete";
/// "close"
pub const BREAD_TEXT_CLOSE: &CStr = c"Mess_Close";
/// "open"
pub const BREAD_TEXT_OPEN: &CStr = c"Mess_Open";
/// "new"
pub const BREAD_TEXT_NEW: &CStr = c"Mess_New";
/// "rename"
pub const BREAD_TEXT_RENAME: &CStr = c"Mess_Rename";
/// "copy"
pub const BREAD_TEXT_COPY: &CStr = c"Mess_Copy";
/// "cut"
pub const BREAD_TEXT_CUT: &CStr = c"Mess_Cut";
/// "paste"
pub const BREAD_TEXT_PASTE: &CStr = c"Mess_Paste";
/// "search"
pub const BREAD_TEXT_SEARCH: &CStr = c"Mess_Search";
/// "download"
pub const BREAD_TEXT_DOWNLOAD: &CStr = c"Mess_Download";
/// "start"
pub const BREAD_TEXT_START: &CStr = c"Mess_Start";
/// "stop"
pub const BREAD_TEXT_STOP: &CStr = c"Mess_Stop";
/// "next"
pub const BREAD_TEXT_NEXT: &CStr = c"Mess_Next";
/// "previous"
pub const BREAD_TEXT_PREVIOUS: &CStr = c"Mess_Previous";
/// "back"
pub const BREAD_TEXT_BACK: &CStr = c"Mess_Back";
/// "menu"
pub const BREAD_TEXT_MENU: &CStr = c"Mess_Menu";
/// "please wait"
pub const BREAD_TEXT_PLEASE_WAIT: &CStr = c"Mess_PleaseWait";
/// "loading"
pub const BREAD_TEXT_LOADING: &CStr = c"Mess_Loading";
/// "downloading"
pub const BREAD_TEXT_DOWNLOADING: &CStr = c"Mess_Downloading";
/// "completed"
pub const BREAD_TEXT_COMPLETED: &CStr = c"Mess_Completed";
/// "failed"
pub const BREAD_TEXT_FAILED: &CStr = c"Mess_Failed";
/// "error"
pub const BREAD_TEXT_ERROR: &CStr = c"Mess_Error";
/// "saved"
pub const BREAD_TEXT_SAVED: &CStr = c"Mess_Saved";
/// "deleted"
pub const BREAD_TEXT_DELETED: &CStr = c"Mess_Deleted";
/// "copied"
pub const BREAD_TEXT_COPIED: &CStr = c"Mess_Copied";
/// "created"
pub const BREAD_TEXT_CREATED: &CStr = c"Mess_Created";
/// "no results"
pub const BREAD_TEXT_NO_RESULTS: &CStr = c"Mess_NoResults";
/// "empty list"
pub const BREAD_TEXT_EMPTY_LIST: &CStr = c"Mess_EmptyList";
/// "file not found"
pub const BREAD_TEXT_FILE_NOT_FOUND: &CStr = c"Mess_FileNotFound";
/// "not available"
pub const BREAD_TEXT_NOT_AVAILABLE: &CStr = c"Mess_NotAvailable";
/// "Not supported"
pub const BREAD_TEXT_NOT_SUPPORTED: &CStr = c"Mess_NotSupported";
/// "already exists"
pub const BREAD_TEXT_ALREADY_EXISTS: &CStr = c"Mess_AlreadyExists";
/// "name"
pub const BREAD_TEXT_NAME: &CStr = c"Mess_Name";
/// "title"
pub const BREAD_TEXT_TITLE: &CStr = c"Mess_Title";
/// "author"
pub const BREAD_TEXT_AUTHOR: &CStr = c"Mess_Author";
/// "date"
pub const BREAD_TEXT_DATE: &CStr = c"Mess_Date";
/// "time"
pub const BREAD_TEXT_TIME: &CStr = c"Mess_Time";
/// "size"
pub const BREAD_TEXT_SIZE: &CStr = c"Mess_Size";
/// "version"
pub const BREAD_TEXT_VERSION: &CStr = c"Mess_Version";
/// "volume"
pub const BREAD_TEXT_VOLUME: &CStr = c"Mess_Volume";
/// "password"
pub const BREAD_TEXT_PASSWORD: &CStr = c"Mess_Password";
/// "username"
pub const BREAD_TEXT_USERNAME: &CStr = c"Mess_Username";
/// "top"
pub const BREAD_TEXT_TOP: &CStr = c"Mess_TopOfFile";
/// "bottom"
pub const BREAD_TEXT_BOTTOM: &CStr = c"Mess_EndOfFile";

extern "C" {
    pub fn brt_probe(library_directory: *const c_char) -> *const c_char;
    pub fn brt_error() -> *const c_char;

    pub fn bread_app_abi_version() -> c_uint;
    pub fn bread_app_cells() -> c_int;
    pub fn bread_app_probe() -> c_int;
    pub fn bread_app_open(options: *const BreadAppOptions) -> *mut BreadApp;
    pub fn bread_app_surface(app: *mut BreadApp, view_id: u64, flags: c_uint) -> c_int;
    /// `milliseconds` -1 waits until something happens (bread-app-runtime 0.3-7).
    pub fn bread_app_poll(app: *mut BreadApp, milliseconds: c_int, input: *mut BrtInput) -> c_int;
    /// The descriptors to wait on with the app's own, and the time until the next poll is due
    /// (-1: none); then [`bread_app_poll`] with 0 (bread-app-runtime 0.3-7).
    pub fn bread_app_poll_fds(app: *mut BreadApp, fds: *mut PollFd, cap: usize, timeout_ms: *mut c_int) -> c_int;
    pub fn bread_app_state(app: *mut BreadApp, state: *mut BrtState) -> c_int;
    /// The launch argument `key` for the current focus change (the file the file manager opened
    /// the app with): 1 copied, 0 none, -1 error (ABI 2 runtimes from bread-app-runtime 0.3-2).
    pub fn bread_app_argument(app: *mut BreadApp, key: *const c_char, value: *mut c_char, capacity: usize) -> c_int;
    pub fn bread_app_present(app: *mut BreadApp, frame: *const BreadAppFrame, extent: *mut usize, occupied: *mut usize) -> c_int;
    pub fn bread_app_speak(app: *mut BreadApp, text: *const c_char) -> c_int;
    pub fn bread_app_speak_after(app: *mut BreadApp, text: *const c_char) -> c_int;
    pub fn bread_app_feedback(app: *mut BreadApp, feedback: c_int) -> c_int;
    pub fn bread_app_backtranslate(app: *mut BreadApp, dots: c_uint, text: *mut u32, cap: usize) -> c_int;
    /// Cells translated together, with the display's table (`computer` 0) or computer braille (1):
    /// the code points written, or -1 (bread-app-runtime 0.3-5).
    pub fn bread_app_backtranslate_cells(app: *mut BreadApp, cells: *const u8, count: usize, computer: c_int, text: *mut u32, capacity: usize) -> c_int;
    /// The serial of the last frame written to the display (bread-app-runtime 0.3-5).
    pub fn bread_app_frame_serial(app: *mut BreadApp) -> u64;
    /// The serial of the frame shown when the last input was pressed (bread-app-runtime 0.3-5).
    pub fn bread_app_input_frame(app: *mut BreadApp) -> u64;
    /// Inputs and widget events dropped since the last call (bread-app-runtime 0.3-5).
    pub fn bread_app_lost(app: *mut BreadApp) -> u64;
    /// The firmware's translation revision; the first call opts into a STATE input when it changes
    /// (bread-app-runtime 0.3-5).
    pub fn bread_app_translation_revision(app: *mut BreadApp, revision: *mut u32) -> c_int;
    /// Translates `size` bytes of UTF-8 as a frame's text would be shown, with its positions; null
    /// on error. Free it with [`bread_app_braille_free`] before closing (bread-app-runtime 0.3-6).
    pub fn bread_app_braille(app: *mut BreadApp, text: *const c_char, size: usize, flags: c_uint, cursor: usize) -> *mut BreadBraille;
    pub fn bread_app_braille_cells(braille: *const BreadBraille, count: *mut usize) -> *const u8;
    pub fn bread_app_braille_length(braille: *const BreadBraille) -> usize;
    pub fn bread_app_braille_cursor_cell(braille: *const BreadBraille) -> usize;
    pub fn bread_app_braille_grade(braille: *const BreadBraille) -> c_int;
    pub fn bread_app_braille_revision(braille: *const BreadBraille) -> u32;
    pub fn bread_app_braille_exact(braille: *const BreadBraille) -> c_int;
    pub fn bread_app_braille_cell_of(braille: *mut BreadBraille, index: usize) -> c_long;
    pub fn bread_app_braille_text_of(braille: *mut BreadBraille, cell: usize, first: *mut usize, last: *mut usize) -> c_long;
    pub fn bread_app_braille_free(braille: *mut BreadBraille);
    pub fn bread_app_home(app: *mut BreadApp) -> c_int;
    pub fn bread_app_focus(app: *mut BreadApp, activity: c_int) -> c_int;

    pub fn bread_app_push(app: *mut BreadApp, screen: u32, flags: c_uint) -> c_int;
    pub fn bread_app_push_surface(app: *mut BreadApp, screen: u32, flags: c_uint) -> c_int;
    pub fn bread_app_message(app: *mut BreadApp, screen: u32, text: *const c_char, timeout_ms: c_uint, feedback: c_int) -> c_int;
    pub fn bread_app_ask(app: *mut BreadApp, screen: u32, question: *const c_char, confirm: *const c_char, cancel: *const c_char, feedback: c_int) -> c_int;
    pub fn bread_app_ask_choice(app: *mut BreadApp, screen: u32, rows: *const BrtRow, count: usize, initial: usize) -> c_int;
    pub fn bread_app_document(app: *mut BreadApp, screen: u32, text: *const c_char) -> c_int;
    pub fn bread_app_wait(app: *mut BreadApp, screen: u32, message: *const c_char, flags: c_uint) -> c_int;
    pub fn bread_app_value(app: *mut BreadApp, screen: u32, label: *const c_char, initial: *const c_char, confirm: *const c_char, cancel: *const c_char, flags: c_uint) -> c_int;
    pub fn bread_app_value_text(app: *mut BreadApp, screen: u32, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_form(app: *mut BreadApp, screen: u32, title: *const c_char, confirm: *const c_char, cancel: *const c_char) -> c_int;
    pub fn bread_app_editor(app: *mut BreadApp, screen: u32, label: *const c_char, initial: *const c_char) -> c_int;
    pub fn bread_app_editor_text(app: *mut BreadApp, screen: u32, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_set_wait(app: *mut BreadApp, screen: u32, message: *const c_char) -> c_int;
    pub fn bread_app_progress(app: *mut BreadApp, screen: u32, done: c_uint, total: c_uint) -> c_int;
    pub fn bread_app_step(app: *mut BreadApp, screen: u32, text: *const c_char) -> c_int;
    pub fn bread_app_pop(app: *mut BreadApp, screen: u32) -> c_int;
    pub fn bread_app_top(app: *mut BreadApp) -> u32;
    pub fn bread_app_event(app: *mut BreadApp, event: *mut BreadEvent) -> c_int;

    pub fn bread_app_rows(app: *mut BreadApp, screen: u32, rows: *const BrtRow, count: usize) -> c_int;
    pub fn bread_app_label(app: *mut BreadApp, screen: u32, row: usize, text: *const c_char) -> c_int;
    /// On a form, an action row among its widgets that keeps the form open (bread-app-runtime 0.4-5).
    pub fn bread_app_insert_row(app: *mut BreadApp, screen: u32, index: usize, id: u32, label: *const c_char) -> c_int;
    pub fn bread_app_remove_row(app: *mut BreadApp, screen: u32, index: usize) -> c_int;
    /// bread-app-runtime 0.3-7.
    pub fn bread_app_move_row(app: *mut BreadApp, screen: u32, from: usize, to: usize) -> c_int;
    pub fn bread_app_cursor(app: *mut BreadApp, screen: u32, row: usize) -> c_int;
    pub fn bread_app_can_back(app: *mut BreadApp, screen: u32, can_back: c_int) -> c_int;
    pub fn bread_app_keys(app: *mut BreadApp, screen: u32, codes: *const u32, count: usize, flags: c_uint) -> c_int;
    pub fn bread_app_key_command(app: *mut BreadApp, code: u32, context: *const c_char, buffer: *mut c_char, size: usize) -> c_int;
    /// What a COMMAND or RAW input means in the keymap `context`: 1 with its command name, 0 none,
    /// -1 error (bread-app-runtime 0.3-5).
    pub fn bread_app_input_command(app: *mut BreadApp, input: *const BrtInput, context: *const c_char, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_system(app: *mut BreadApp, kind: c_int, dialog: *const BrtSystemDialog, id: *mut u32) -> c_int;
    /// The firmware's six-key entry on a QWERTY keyboard, for the whole device (bread-app-runtime 0.4-1).
    pub fn bread_app_perkins(app: *mut BreadApp, on: c_int) -> c_int;
    pub fn bread_app_system_close(app: *mut BreadApp, id: u32) -> c_int;
    pub fn bread_app_add_toggle(app: *mut BreadApp, screen: u32, id: u32, label: *const c_char, on: *const c_char, off: *const c_char, initial: c_int) -> c_int;
    pub fn bread_app_set_toggle(app: *mut BreadApp, screen: u32, id: u32, state: c_int) -> c_int;
    pub fn bread_app_toggle_state(app: *mut BreadApp, screen: u32, id: u32) -> c_int;
    pub fn bread_app_add_text(app: *mut BreadApp, screen: u32, id: u32, label: *const c_char, initial: *const c_char, flags: c_uint) -> c_int;
    pub fn bread_app_set_text(app: *mut BreadApp, screen: u32, id: u32, value: *const c_char) -> c_int;
    pub fn bread_app_text_value(app: *mut BreadApp, screen: u32, id: u32, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_add_choice(app: *mut BreadApp, screen: u32, id: u32, label: *const c_char, options: *const *const c_char, count: usize, initial: usize) -> c_int;
    pub fn bread_app_set_choice(app: *mut BreadApp, screen: u32, id: u32, index: usize) -> c_int;
    pub fn bread_app_choice_value(app: *mut BreadApp, screen: u32, id: u32) -> c_int;
    pub fn bread_app_add_status(app: *mut BreadApp, screen: u32, id: u32, text: *const c_char, flags: c_uint) -> c_int;
    pub fn bread_app_add_progress(app: *mut BreadApp, screen: u32, id: u32, label: *const c_char, flags: c_uint) -> c_int;
    pub fn bread_app_update_progress(app: *mut BreadApp, screen: u32, id: u32, done: c_uint, total: c_uint, step: *const c_char) -> c_int;
    pub fn bread_app_set_status(app: *mut BreadApp, screen: u32, id: u32, text: *const c_char, announce: c_int) -> c_int;
    pub fn bread_app_toast(app: *mut BreadApp, text: *const c_char, feedback: c_int, flags: c_uint) -> c_int;
    pub fn bread_app_translate(app: *mut BreadApp, id: *const c_char, speech: c_int, buffer: *mut c_char, size: usize) -> c_int;

    // File helpers and the file picker (bread-app-runtime 0.4-2).
    pub fn bread_app_file_name(app: *mut BreadApp, name: *const c_char) -> c_int;
    pub fn bread_app_file_sort(app: *mut BreadApp) -> c_int;
    pub fn bread_app_set_file_sort(app: *mut BreadApp, order: c_int) -> c_int;
    pub fn bread_app_storage(app: *mut BreadApp, index: usize, path: *mut c_char, path_size: usize, label: *mut c_char, label_size: usize, flags: *mut c_uint) -> c_int;
    pub fn bread_app_file_alias(app: *mut BreadApp, path: *const c_char, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_pick_file(app: *mut BreadApp, screen: u32, pick: *const BreadPick) -> c_int;
    pub fn bread_app_picked_path(app: *mut BreadApp, screen: u32, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_picked(app: *mut BreadApp, screen: u32, picked: *mut BreadPicked) -> c_int;
    pub fn bread_app_picked_text(app: *mut BreadApp, screen: u32, what: c_int, buffer: *mut c_char, size: usize) -> c_int;
    pub fn bread_app_file_change(app: *mut BreadApp, screen: u32, from: *mut c_char, from_size: usize, to: *mut c_char, to_size: usize) -> c_int;

    pub fn bread_app_close(app: *mut BreadApp) -> c_int;
    pub fn bread_app_error() -> *const c_char;

    // Documents (bread-app-runtime 0.4-1).
    pub fn bread_app_doc(app: *mut BreadApp, screen: u32, flags: c_uint) -> c_int;
    /// `display` [`usize::MAX`]: the cursor's line. Clears the changed state.
    pub fn bread_app_doc_set_text(app: *mut BreadApp, screen: u32, text: *const c_char, size: usize, cursor: usize, display: usize) -> c_int;
    /// A new NUL-terminated buffer to `free()`, its length in `size`; null on error.
    pub fn bread_app_doc_text(app: *mut BreadApp, screen: u32, size: *mut usize) -> *mut c_char;
    pub fn bread_app_doc_state(app: *mut BreadApp, screen: u32, state: *mut BreadDocState) -> c_int;
    /// [`usize::MAX`] keeps either.
    pub fn bread_app_doc_set_cursor(app: *mut BreadApp, screen: u32, cursor: usize, display: usize) -> c_int;
    pub fn bread_app_doc_select(app: *mut BreadApp, screen: u32, start: usize, end: usize) -> c_int;
    pub fn bread_app_doc_replace(app: *mut BreadApp, screen: u32, text: *const c_char, size: usize) -> c_int;
    pub fn bread_app_doc_set_changed(app: *mut BreadApp, screen: u32, changed: c_int) -> c_int;
    pub fn bread_app_doc_set_flags(app: *mut BreadApp, screen: u32, flags: c_uint, mask: c_uint) -> c_int;
    pub fn bread_app_doc_command(app: *mut BreadApp, screen: u32, command: c_int) -> c_int;
    pub fn bread_app_doc_brf(app: *mut BreadApp, screen: u32, cells: c_int, lines: c_int) -> c_int;
    pub fn bread_app_doc_paginate(app: *mut BreadApp, screen: u32, paginate: c_int) -> c_int;
    pub fn bread_app_doc_position(app: *mut BreadApp, screen: u32, page: *mut c_int, line: *mut c_int, column: *mut c_int) -> c_int;
    pub fn bread_app_doc_filter(app: *mut BreadApp, screen: u32, dots: c_uint) -> c_int;
    /// `number` 0: the lowest free; `position` [`usize::MAX`]: the word at the cursor. Returns the number.
    pub fn bread_app_doc_bookmark(app: *mut BreadApp, screen: u32, number: c_int, position: usize) -> c_int;
    pub fn bread_app_doc_bookmark_go(app: *mut BreadApp, screen: u32, number: c_int) -> c_int;
    pub fn bread_app_doc_bookmark_remove(app: *mut BreadApp, screen: u32, number: c_int) -> c_int;
    pub fn bread_app_doc_bookmarks(app: *mut BreadApp, screen: u32, list: *mut BreadBookmark, capacity: usize) -> c_int;
    pub fn bread_app_doc_set_bookmarks(app: *mut BreadApp, screen: u32, list: *const BreadBookmark, count: usize) -> c_int;

    // Device facts and encodings (bread-app-runtime 0.4-3).
    pub fn bread_app_device(app: *mut BreadApp, device: *mut BreadDevice) -> c_int;
    /// The count, which may exceed `capacity`; the strings stay valid until the next call for the
    /// same list.
    pub fn bread_app_encodings(app: *mut BreadApp, brf: c_int, list: *mut BreadEncoding, capacity: usize) -> c_int;
}

// The device's layouts (32-bit ARM EABI: 64-bit fields 8-aligned), checked when building for it.
#[cfg(target_arch = "arm")]
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<BrtRow>() == 8);
    assert!(size_of::<BrtState>() == 40 && align_of::<BrtState>() == 8);
    assert!(offset_of!(BrtState, focus_epoch) == 24 && offset_of!(BrtState, current) == 36);
    assert!(size_of::<BrtInput>() == 32 && offset_of!(BrtInput, value) == 12 && offset_of!(BrtInput, generation) == 16);
    assert!(size_of::<BreadAppOptions>() == 20);
    assert!(size_of::<BreadAppFrame>() == 32 && offset_of!(BreadAppFrame, dots) == 28);
    assert!(size_of::<BreadEvent>() == 16);
    assert!(size_of::<BreadPick>() == 40 && offset_of!(BreadPick, encoding) == 36);
    assert!(size_of::<BreadPicked>() == 32 && offset_of!(BreadPicked, file_size) == 16);
    assert!(size_of::<BreadDocState>() == 40 && offset_of!(BreadDocState, crlf) == 36);
    assert!(size_of::<BreadBookmark>() == 8);
    assert!(size_of::<BreadDevice>() == 104 && offset_of!(BreadDevice, version) == 72);
    assert!(size_of::<BreadEncoding>() == 8);
};

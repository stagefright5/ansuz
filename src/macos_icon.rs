use std::sync::OnceLock;

use rune::Pixels;

static DARK_PREVIEW_RGBA: &[u8] = include_bytes!("../assets/icon-dark-96.rgba");
static LIGHT_PREVIEW_RGBA: &[u8] = include_bytes!("../assets/icon-light-96.rgba");

#[cfg(target_os = "macos")]
static DARK_DOCK_PNG: &[u8] = include_bytes!("../assets/icon-dark-256.png");
#[cfg(target_os = "macos")]
static LIGHT_DOCK_PNG: &[u8] = include_bytes!("../assets/icon-light-256.png");

static DARK_PIXELS: OnceLock<Pixels> = OnceLock::new();
static LIGHT_PIXELS: OnceLock<Pixels> = OnceLock::new();

/// High-DPI 96×96 squircle app icon pixels for rendering live Dark/Light previews in Settings.
pub fn preview_pixels(dark: bool) -> Pixels {
    if dark {
        DARK_PIXELS
            .get_or_init(|| Pixels::from_rgba(96, 96, DARK_PREVIEW_RGBA.to_vec()))
            .clone()
    } else {
        LIGHT_PIXELS
            .get_or_init(|| Pixels::from_rgba(96, 96, LIGHT_PREVIEW_RGBA.to_vec()))
            .clone()
    }
}

/// Dynamically sets the running macOS Dock & App Switcher icon to match the selected Dark or Light
/// Ansuz (ᚨ) icon variant. Safe no-op on non-macOS targets or headless/test runs.
#[cfg(target_os = "macos")]
pub fn apply_dock_icon(dark: bool, headless: bool) {
    if headless {
        return;
    }

    use std::ffi::{c_char, c_void};

    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }

    type Msg0 = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type Msg1Ptr = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void;
    type Msg1Void = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
    type MsgData =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_void, usize) -> *mut c_void;

    let bytes = if dark { DARK_DOCK_PNG } else { LIGHT_DOCK_PNG };

    unsafe {
        let msg0: Msg0 = std::mem::transmute(objc_msgSend as *const ());
        let msg1_ptr: Msg1Ptr = std::mem::transmute(objc_msgSend as *const ());
        let msg1_void: Msg1Void = std::mem::transmute(objc_msgSend as *const ());
        let msg_data: MsgData = std::mem::transmute(objc_msgSend as *const ());

        let ns_app_cls = objc_getClass(c"NSApplication".as_ptr());
        let ns_data_cls = objc_getClass(c"NSData".as_ptr());
        let ns_image_cls = objc_getClass(c"NSImage".as_ptr());
        if ns_app_cls.is_null() || ns_data_cls.is_null() || ns_image_cls.is_null() {
            return;
        }

        let sel_shared = sel_registerName(c"sharedApplication".as_ptr());
        let app = msg0(ns_app_cls, sel_shared);
        if app.is_null() {
            return;
        }

        let sel_data = sel_registerName(c"dataWithBytes:length:".as_ptr());
        let data = msg_data(
            ns_data_cls,
            sel_data,
            bytes.as_ptr().cast::<c_void>(),
            bytes.len(),
        );
        if data.is_null() {
            return;
        }

        let sel_alloc = sel_registerName(c"alloc".as_ptr());
        let sel_init_data = sel_registerName(c"initWithData:".as_ptr());
        let sel_set_icon = sel_registerName(c"setApplicationIconImage:".as_ptr());
        let sel_release = sel_registerName(c"release".as_ptr());

        let img_alloc = msg0(ns_image_cls, sel_alloc);
        if img_alloc.is_null() {
            return;
        }
        let img = msg1_ptr(img_alloc, sel_init_data, data);
        if !img.is_null() {
            msg1_void(app, sel_set_icon, img);
            msg0(img, sel_release);
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn apply_dock_icon(_dark: bool, _headless: bool) {}

/// Extracts the underlying AppKit `NSView*` from a Rune [`NativeView`], configures an opaque
/// cinema-black backing layer so transparent hole-punches never leak the desktop, and retains it
/// for VLC's worker thread. Returns `None` in headless/test runs or off the main thread.
#[cfg(target_os = "macos")]
pub fn prepare_video_nsview(slot: &rune::NativeView) -> Option<usize> {
    use rune::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::{c_char, c_void};

    if !slot.is_backed() {
        return None;
    }
    let handle = slot.window_handle().ok()?;
    let ns_view = match handle.as_raw() {
        RawWindowHandle::AppKit(h) => h.ns_view.as_ptr(),
        _ => return None,
    };
    if ns_view.is_null() {
        return None;
    }

    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }

    type Msg0 = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type Msg1Bool = unsafe extern "C" fn(*mut c_void, *mut c_void, bool);
    type Msg1Ptr = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
    type MsgRgba = unsafe extern "C" fn(*mut c_void, *mut c_void, f64, f64, f64, f64) -> *mut c_void;

    unsafe {
        let msg0: Msg0 = std::mem::transmute(objc_msgSend as *const ());
        let msg1_bool: Msg1Bool = std::mem::transmute(objc_msgSend as *const ());
        let msg1_ptr: Msg1Ptr = std::mem::transmute(objc_msgSend as *const ());
        let msg_rgba: MsgRgba = std::mem::transmute(objc_msgSend as *const ());

        // Ensure layer-backed view with opaque cinema-black background (#050506)
        let sel_wants_layer = sel_registerName(c"setWantsLayer:".as_ptr());
        msg1_bool(ns_view, sel_wants_layer, true);

        let sel_layer = sel_registerName(c"layer".as_ptr());
        let layer = msg0(ns_view, sel_layer);
        if !layer.is_null() {
            let ns_color_cls = objc_getClass(c"NSColor".as_ptr());
            if !ns_color_cls.is_null() {
                let sel_rgba = sel_registerName(c"colorWithSRGBRed:green:blue:alpha:".as_ptr());
                let sel_cgcolor = sel_registerName(c"CGColor".as_ptr());
                let sel_set_bg = sel_registerName(c"setBackgroundColor:".as_ptr());
                let bg_ns = msg_rgba(ns_color_cls, sel_rgba, 0.02, 0.02, 0.024, 1.0);
                if !bg_ns.is_null() {
                    let cg = msg0(bg_ns, sel_cgcolor);
                    if !cg.is_null() {
                        msg1_ptr(layer, sel_set_bg, cg);
                    }
                }
            }
        }

        // Retain strong reference for VLC worker lifetime
        let sel_retain = sel_registerName(c"retain".as_ptr());
        msg0(ns_view, sel_retain);
    }

    Some(ns_view as usize)
}

#[cfg(not(target_os = "macos"))]
pub fn prepare_video_nsview(_slot: &rune::NativeView) -> Option<usize> {
    None
}

/// Releases the retained `NSView*` safely on the AppKit main dispatch queue after libVLC teardown.
#[cfg(target_os = "macos")]
pub fn release_nsview_on_main(ns_view_addr: usize) {
    use std::ffi::{c_char, c_void};

    if ns_view_addr == 0 {
        return;
    }

    #[link(name = "System", kind = "dylib")]
    unsafe extern "C" {
        static _dispatch_main_q: u8;
        fn dispatch_async_f(
            queue: *const u8,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
    }

    extern "C" fn release_cb(ctx: *mut c_void) {
        unsafe extern "C" {
            fn sel_registerName(name: *const c_char) -> *mut c_void;
            fn objc_msgSend();
        }
        type Msg0 = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
        unsafe {
            if !ctx.is_null() {
                let msg0: Msg0 = std::mem::transmute(objc_msgSend as *const ());
                let sel_release = sel_registerName(c"release".as_ptr());
                msg0(ctx, sel_release);
            }
        }
    }

    unsafe {
        dispatch_async_f(
            &_dispatch_main_q,
            ns_view_addr as *mut c_void,
            release_cb,
        );
    }
}

#[cfg(not(target_os = "macos"))]
pub fn release_nsview_on_main(_ns_view_addr: usize) {}

/// Hides or reveals the macOS pointer via Apple's refcount-free, idempotent
/// `+[NSCursor setHiddenUntilMouseMoves:]` API (the same mechanism QuickTime and Safari use
/// during video playback so the cursor vanishes immediately even while stationary and
/// reappears the instant the user touches the mouse or trackpad).
#[cfg(target_os = "macos")]
pub fn set_cursor_hidden_until_mouse_moves(hidden: bool, headless: bool) {
    if headless {
        return;
    }

    use std::ffi::{c_char, c_void};

    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }

    type Msg1Bool = unsafe extern "C" fn(*mut c_void, *mut c_void, bool);

    unsafe {
        let cls = objc_getClass(c"NSCursor".as_ptr());
        if cls.is_null() {
            return;
        }
        let sel = sel_registerName(c"setHiddenUntilMouseMoves:".as_ptr());
        let msg: Msg1Bool = std::mem::transmute(objc_msgSend as *const ());
        msg(cls, sel, hidden);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_cursor_hidden_until_mouse_moves(_hidden: bool, _headless: bool) {}

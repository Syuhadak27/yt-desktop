//! Small helpers around AppKit / Foundation primitives.
//!
//! Everything here is called from the main thread, inside an autorelease
//! pool supplied by `main` or by AppKit's event loop.

use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::{NSAutoreleasePool, NSString};
use objc::runtime::BOOL;
use objc::{class, msg_send, sel, sel_impl};
use std::ffi::CStr;

/// Shared `NSUserDefaults` instance. (The `cocoa` trait constructor returns
/// `Self`, which cannot be inferred, so go through the runtime directly.)
pub unsafe fn defaults() -> id {
    msg_send![class!(NSUserDefaults), standardUserDefaults]
}

/// Autoreleased `NSString` from a Rust `&str`.
pub unsafe fn ns(s: &str) -> id {
    NSString::alloc(nil).init_str(s).autorelease()
}

/// Copy an `NSString` into a Rust `String`. Returns `None` for nil.
pub unsafe fn string_from_ns(value: id) -> Option<String> {
    if value.is_null() {
        return None;
    }
    let ptr: *const std::os::raw::c_char = msg_send![value, UTF8String];
    if ptr.is_null() {
        return None;
    }
    Some(CStr::from_ptr(ptr).to_string_lossy().into_owned())
}

pub unsafe fn set_default_string(key: &str, value: &str) {
    let store = defaults();
    let _: () = msg_send![store, setObject: ns(value) forKey: ns(key)];
}

pub unsafe fn get_default_string(key: &str, fallback: &str) -> String {
    let store = defaults();
    let value: id = msg_send![store, objectForKey: ns(key)];
    string_from_ns(value).unwrap_or_else(|| fallback.to_owned())
}

pub unsafe fn set_default_bool(key: &str, value: bool) {
    let _: () = msg_send![defaults(), setBool: if value { YES } else { NO } forKey: ns(key)];
}

pub unsafe fn get_default_bool(key: &str, fallback: bool) -> bool {
    let store = defaults();
    let value: id = msg_send![store, objectForKey: ns(key)];
    if value.is_null() {
        return fallback;
    }
    let state: BOOL = msg_send![defaults(), boolForKey: ns(key)];
    state != NO
}

pub unsafe fn remove_default(key: &str) {
    let _: () = msg_send![defaults(), removeObjectForKey: ns(key)];
}

pub unsafe fn set_default_float(key: &str, value: f32) {
    let store = defaults();
    let _: () = msg_send![store, setFloat: value forKey: ns(key)];
}

pub unsafe fn get_default_float(key: &str, fallback: f32) -> f32 {
    let store = defaults();
    let value: f32 = msg_send![store, floatForKey: ns(key)];
    if value == 0.0 {
        // An unset key and an explicit zero are indistinguishable here; frame
        // values are never legitimately zero in this app.
        fallback
    } else {
        value
    }
}

/// Apply the saved appearance to a view. Setting it on a content view cascades
/// to its subviews unless a subview overrides it.
pub unsafe fn apply_appearance_to(view: id) {
    let appearance = crate::settings::appearance_object();
    let _: () = msg_send![view, setAppearance: appearance];
}

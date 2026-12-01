//! Small helpers around AppKit / Foundation primitives.
//!
//! Everything here is called from the main thread, inside an autorelease
//! pool supplied by `main` or by AppKit's event loop.

use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::{NSAutoreleasePool, NSString, NSUserDefaults};
use objc::{msg_send, sel, sel_impl};
use std::ffi::CStr;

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
    let defaults = NSUserDefaults::standardUserDefaults();
    let _: () = msg_send![defaults, setObject: ns(value) forKey: ns(key)];
}

pub unsafe fn get_default_string(key: &str, fallback: &str) -> String {
    let defaults = NSUserDefaults::standardUserDefaults();
    let value: id = msg_send![defaults, objectForKey: ns(key)];
    string_from_ns(value).unwrap_or_else(|| fallback.to_owned())
}

pub unsafe fn set_default_bool(key: &str, value: bool) {
    NSUserDefaults::standardUserDefaults().setBool_forKey_(if value { YES } else { NO }, ns(key));
}

pub unsafe fn get_default_bool(key: &str, fallback: bool) -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let value: id = msg_send![defaults, objectForKey: ns(key)];
    if value.is_null() {
        return fallback;
    }
    NSUserDefaults::standardUserDefaults().bool_forKey_(ns(key)) != NO
}

pub unsafe fn remove_default(key: &str) {
    NSUserDefaults::standardUserDefaults().removeObject_forKey_(ns(key));
}

pub unsafe fn set_default_float(key: &str, value: f32) {
    let defaults = NSUserDefaults::standardUserDefaults();
    let _: () = msg_send![defaults, setFloat: value forKey: ns(key)];
}

pub unsafe fn get_default_float(key: &str, fallback: f32) -> f32 {
    let defaults = NSUserDefaults::standardUserDefaults();
    let value: f32 = msg_send![defaults, floatForKey: ns(key)];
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

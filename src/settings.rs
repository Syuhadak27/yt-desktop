//! Preferences backed by `NSUserDefaults`.
//!
//! Keys mirror the short Settings pages of the reference app, reduced to the
//! options that the native desktop shell can actually honour today.

use crate::util::{
    get_default_bool, get_default_string, ns, remove_default, set_default_bool, set_default_string,
};
use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::NSAutoreleasePool;
use objc::{class, msg_send, sel, sel_impl};

pub const KEY_APPEARANCE: &str = "appearance";
pub const KEY_STARTUP_TAB: &str = "startupTab";
pub const KEY_QUALITY: &str = "defaultQuality";
pub const KEY_SPONSORBLOCK: &str = "sponsorBlock";
pub const KEY_DEARROW: &str = "deArrow";
pub const KEY_REMEMBER_FRAME: &str = "rememberFrame";
pub const KEY_SELECTED_TAB: &str = "selectedTab";

pub const TABS: [&str; 4] = ["Home", "Subscriptions", "History", "Playlists"];
pub const QUALITIES: [&str; 5] = ["Auto", "1080p", "720p", "480p", "360p"];

#[derive(Debug, Clone)]
pub struct Preferences {
    pub appearance: String,
    pub startup_tab: String,
    pub quality: String,
    pub sponsor_block: bool,
    pub de_arrow: bool,
    pub remember_frame: bool,
}

impl Preferences {
    pub fn load() -> Self {
        unsafe {
            Self {
                appearance: get_default_string(KEY_APPEARANCE, "system"),
                startup_tab: get_default_string(KEY_STARTUP_TAB, "Home"),
                quality: get_default_string(KEY_QUALITY, "Auto"),
                sponsor_block: get_default_bool(KEY_SPONSORBLOCK, true),
                de_arrow: get_default_bool(KEY_DEARROW, false),
                remember_frame: get_default_bool(KEY_REMEMBER_FRAME, true),
            }
        }
    }

    pub fn reset() {
        unsafe {
            for key in [
                KEY_APPEARANCE,
                KEY_STARTUP_TAB,
                KEY_QUALITY,
                KEY_SPONSORBLOCK,
                KEY_DEARROW,
                KEY_REMEMBER_FRAME,
                KEY_SELECTED_TAB,
            ] {
                remove_default(key);
            }
            for suffix in ["x", "y", "w", "h"] {
                remove_default(&format!("frame.window.{suffix}"));
            }
        }
    }
}

/// Control tags used by the generic `controlChanged:` action.
pub mod tag {
    pub const APPEARANCE: isize = 1;
    pub const STARTUP_TAB: isize = 2;
    pub const QUALITY: isize = 3;
    pub const SPONSORBLOCK: isize = 4;
    pub const DEARROW: isize = 5;
    pub const REMEMBER_FRAME: isize = 6;
}

/// Handle any Preferences control from one selector.
pub unsafe fn control_changed(tag: isize, sender: id) {
    match tag {
        tag::APPEARANCE => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = ["system", "light", "dark"]
                .get(index.max(0) as usize)
                .copied()
                .unwrap_or("system");
            set_default_string(KEY_APPEARANCE, value);
        }
        tag::STARTUP_TAB => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = TABS.get(index.max(0) as usize).copied().unwrap_or("Home");
            set_default_string(KEY_STARTUP_TAB, value);
        }
        tag::QUALITY => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = QUALITIES
                .get(index.max(0) as usize)
                .copied()
                .unwrap_or("Auto");
            set_default_string(KEY_QUALITY, value);
        }
        tag::SPONSORBLOCK => set_default_bool(KEY_SPONSORBLOCK, checkbox_on(sender)),
        tag::DEARROW => set_default_bool(KEY_DEARROW, checkbox_on(sender)),
        tag::REMEMBER_FRAME => set_default_bool(KEY_REMEMBER_FRAME, checkbox_on(sender)),
        _ => {}
    }
}

unsafe fn checkbox_on(sender: id) -> bool {
    let state: isize = msg_send![sender, state];
    state != NO as isize
}

/// `NSAppearance` object for the saved preference. `nil` means "inherit the
/// system appearance" (we do not write a global system setting).
pub unsafe fn appearance_object() -> id {
    let prefs = Preferences::load();
    let name = match prefs.appearance.as_str() {
        "light" => "NSAppearanceNameAqua",
        "dark" => "NSAppearanceNameDarkAqua",
        _ => return nil,
    };
    let appearance: id = msg_send![class!(NSAppearance), appearanceNamed: ns(name)];
    appearance
}

pub fn index_of_string(options: &[&str], value: &str) -> isize {
    options.iter().position(|v| *v == value).unwrap_or(0) as isize
}

pub fn checkbox_state(value: bool) -> isize {
    if value {
        YES as isize
    } else {
        NO as isize
    }
}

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
pub const KEY_RYD: &str = "returnYouTubeDislike";
pub const KEY_AUTOPLAY: &str = "autoplay";
pub const KEY_CAPTION_SIZE: &str = "captionSize";
pub const KEY_SLEEP_TIMER: &str = "sleepTimer";
pub const KEY_LANGUAGE: &str = "language";
pub const KEY_SEARCH_QUERY: &str = "searchQuery";

pub const TABS: [&str; 6] = [
    "Home",
    "Subscriptions",
    "History",
    "Playlists",
    "Watch later",
    "Search",
];
pub const QUALITIES: [&str; 5] = ["Auto", "1080p", "720p", "480p", "360p"];
pub const CAPTION_SIZES: [&str; 3] = ["Small", "Medium", "Large"];
pub const SLEEP_TIMERS: [&str; 4] = ["Off", "15 min", "30 min", "60 min"];
pub const LANGUAGES: [&str; 2] = ["English", "Español"];

#[derive(Debug, Clone)]
pub struct Preferences {
    pub appearance: String,
    pub startup_tab: String,
    pub quality: String,
    pub sponsor_block: bool,
    pub de_arrow: bool,
    pub remember_frame: bool,
    pub ryd: bool,
    pub autoplay: bool,
    pub caption_size: String,
    pub sleep_timer: String,
    pub language: String,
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
                ryd: get_default_bool(KEY_RYD, true),
                autoplay: get_default_bool(KEY_AUTOPLAY, true),
                caption_size: get_default_string(KEY_CAPTION_SIZE, "Medium"),
                sleep_timer: get_default_string(KEY_SLEEP_TIMER, "Off"),
                language: get_default_string(KEY_LANGUAGE, "English"),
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
                KEY_RYD,
                KEY_AUTOPLAY,
                KEY_CAPTION_SIZE,
                KEY_SLEEP_TIMER,
                KEY_LANGUAGE,
                KEY_SEARCH_QUERY,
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
    pub const RYD: isize = 7;
    pub const AUTOPLAY: isize = 8;
    pub const CAPTION_SIZE: isize = 9;
    pub const SLEEP_TIMER: isize = 10;
    pub const LANGUAGE: isize = 11;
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
        tag::RYD => set_default_bool(KEY_RYD, checkbox_on(sender)),
        tag::AUTOPLAY => set_default_bool(KEY_AUTOPLAY, checkbox_on(sender)),
        tag::CAPTION_SIZE => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = CAPTION_SIZES
                .get(index.max(0) as usize)
                .copied()
                .unwrap_or("Medium");
            set_default_string(KEY_CAPTION_SIZE, value);
        }
        tag::SLEEP_TIMER => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = SLEEP_TIMERS
                .get(index.max(0) as usize)
                .copied()
                .unwrap_or("Off");
            set_default_string(KEY_SLEEP_TIMER, value);
        }
        tag::LANGUAGE => {
            let index: isize = msg_send![sender, indexOfSelectedItem];
            let value = LANGUAGES
                .get(index.max(0) as usize)
                .copied()
                .unwrap_or("English");
            set_default_string(KEY_LANGUAGE, value);
        }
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

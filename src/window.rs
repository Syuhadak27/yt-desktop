//! Native windows: library shell, Preferences and About.

use crate::library::Library;
use crate::settings::{self, Preferences, CAPTION_SIZES, LANGUAGES, QUALITIES, SLEEP_TIMERS, TABS};
use crate::updater;
use crate::util::{
    apply_appearance_to, get_default_float, get_default_string, ns, set_default_float,
    set_default_string,
};
use cocoa::appkit::{NSApp, NSBackingStoreBuffered, NSView, NSWindow, NSWindowStyleMask};
use cocoa::base::{id, nil, selector, NO, YES};
use cocoa::foundation::{NSAutoreleasePool, NSPoint, NSRect, NSSize};
use objc::{class, msg_send, sel, sel_impl};

const WIDTH: f64 = 960.0;
const HEIGHT: f64 = 680.0;
const LIST_TAG: isize = 61;
const PLAYER_TAG: isize = 70;
const SEEK_TAG: isize = 71;
const TIME_TAG: isize = 72;
const STATUS_TAG: isize = 73;

unsafe fn label(rect: NSRect, text: &str, size: f64, bold: bool) -> id {
    let tf: id = msg_send![class!(NSTextField), alloc];
    let tf: id = msg_send![tf, initWithFrame: rect];
    let _: () = msg_send![tf, setStringValue: ns(text)];
    let _: () = msg_send![tf, setEditable: NO];
    let _: () = msg_send![tf, setSelectable: NO];
    let _: () = msg_send![tf, setBezeled: NO];
    let _: () = msg_send![tf, setDrawsBackground: NO];
    let font: id = if bold {
        msg_send![class!(NSFont), boldSystemFontOfSize: size]
    } else {
        msg_send![class!(NSFont), systemFontOfSize: size]
    };
    let _: () = msg_send![tf, setFont: font];
    let _: () = msg_send![tf, setLineBreakMode: 0usize];
    let _: () = msg_send![tf, setUsesSingleLineMode: NO];
    tf.autorelease()
}

unsafe fn button(
    rect: NSRect,
    title: &str,
    target: id,
    action: &str,
    tag: isize,
    enabled: bool,
) -> id {
    let b: id = msg_send![class!(NSButton), alloc];
    let b: id = msg_send![b, initWithFrame: rect];
    let _: () = msg_send![b, setTitle: ns(title)];
    let _: () = msg_send![b, setBezelStyle: 1isize]; // NSBezelStyleRounded
    let _: () = msg_send![b, setTarget: target];
    let _: () = msg_send![b, setAction: selector(action)];
    let _: () = msg_send![b, setTag: tag];
    let _: () = msg_send![b, setEnabled: if enabled { YES } else { NO }];
    b.autorelease()
}

unsafe fn checkbox(rect: NSRect, title: &str, target: id, tag: isize, on: bool) -> id {
    let b: id = msg_send![class!(NSButton), alloc];
    let b: id = msg_send![b, initWithFrame: rect];
    let _: () = msg_send![b, setTitle: ns(title)];
    let _: () = msg_send![b, setTarget: target];
    let _: () = msg_send![b, setAction: selector("controlChanged:")];
    let _: () = msg_send![b, setButtonType: 3isize]; // NSSwitchButton
    let _: () = msg_send![b, setTag: tag];
    let _: () = msg_send![b, setState: settings::checkbox_state(on)];
    b.autorelease()
}

unsafe fn popup(
    rect: NSRect,
    options: &[&str],
    selected: isize,
    target: id,
    action: &str,
    tag: isize,
) -> id {
    let p: id = msg_send![class!(NSPopUpButton), alloc];
    let p: id = msg_send![p, initWithFrame: rect pullsDown: NO];
    for option in options {
        let _: () = msg_send![p, addItemWithTitle: ns(option)];
    }
    let _: () = msg_send![p, selectItemAtIndex: selected];
    let _: () = msg_send![p, setTarget: target];
    let _: () = msg_send![p, setAction: selector(action)];
    let _: () = msg_send![p, setTag: tag];
    p.autorelease()
}

unsafe fn slider(
    rect: NSRect,
    min: f64,
    max: f64,
    value: f64,
    target: id,
    action: &str,
    tag: isize,
) -> id {
    let s: id = msg_send![class!(NSSlider), alloc];
    let s: id = msg_send![s, initWithFrame: rect];
    let _: () = msg_send![s, setMinValue: min];
    let _: () = msg_send![s, setMaxValue: max];
    let _: () = msg_send![s, setDoubleValue: value];
    let _: () = msg_send![s, setTarget: target];
    let _: () = msg_send![s, setAction: selector(action)];
    let _: () = msg_send![s, setTag: tag];
    s.autorelease()
}

/// The window UI updates should target. `keyWindow` is nil while the app is
/// still activating (for example inside `applicationDidFinishLaunching:`), so
/// fall back to the main window and then to the first window we own.
pub unsafe fn active_window() -> id {
    let app = NSApp();
    let mut window: id = msg_send![app, keyWindow];
    if window.is_null() {
        window = msg_send![app, mainWindow];
    }
    if window.is_null() {
        let windows: id = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        if count > 0 {
            window = msg_send![windows, objectAtIndex: 0usize];
        }
    }
    window
}

unsafe fn find_view(window: id, tag: isize) -> id {
    if window.is_null() {
        return nil;
    }
    let content: id = msg_send![window, contentView];
    if content.is_null() {
        return nil;
    }
    let view: id = msg_send![content, viewWithTag: tag];
    view
}

pub unsafe fn set_status(text: &str) {
    let view = find_view(active_window(), STATUS_TAG);
    if !view.is_null() {
        let _: () = msg_send![view, setStringValue: ns(text)];
    }
}

pub unsafe fn player_container() -> id {
    find_view(active_window(), PLAYER_TAG)
}

pub unsafe fn set_time_label(text: &str) {
    let view = find_view(active_window(), TIME_TAG);
    if !view.is_null() {
        let _: () = msg_send![view, setStringValue: ns(text)];
    }
}

pub unsafe fn set_seek_value(value: f64, max: f64) {
    let view = find_view(active_window(), SEEK_TAG);
    if !view.is_null() {
        if max > 0.0 {
            let _: () = msg_send![view, setMaxValue: max];
        }
        let _: () = msg_send![view, setDoubleValue: value];
    }
}

pub unsafe fn selected_index() -> usize {
    let view = find_view(active_window(), LIST_TAG);
    if view.is_null() {
        return 0;
    }
    let index: isize = msg_send![view, indexOfSelectedItem];
    index.max(0) as usize
}

pub unsafe fn select_index(index: usize) {
    let view = find_view(active_window(), LIST_TAG);
    if !view.is_null() {
        let _: () = msg_send![view, selectItemAtIndex: index as isize];
    }
}

/// Repopulate the library popup for the active tab and remember the ID order
/// in the controller's `_list` ivar (as boxed pointer bits).
pub unsafe fn refresh_main(controller: id) {
    let tab: usize = get_default_string(settings::KEY_SELECTED_TAB, "Home")
        .parse()
        .unwrap_or(0);
    let query = get_default_string(settings::KEY_SEARCH_QUERY, "");
    let library = Library::load();
    let ids = library.tab_ids(tab, &query);
    let lines: Vec<String> = ids
        .iter()
        .filter_map(|id| library.find(id))
        .map(|item| library.item_line(item))
        .collect();

    let popup = find_view(active_window(), LIST_TAG);
    if !popup.is_null() {
        let _: () = msg_send![popup, removeAllItems];
        for line in &lines {
            let _: () = msg_send![popup, addItemWithTitle: ns(line)];
        }
        if lines.is_empty() {
            let _: () = msg_send![popup, addItemWithTitle: ns("No items — use \"Add Video…\"")];
        }
    }

    let boxed = Box::into_raw(Box::new(ids)) as usize;
    let old = *(*controller).get_ivar::<usize>("_list");
    if old != 0 {
        drop(Box::from_raw(old as *mut Vec<String>));
    }
    *(*controller).get_mut_ivar::<usize>("_list") = boxed;

    set_status(&format!(
        "{} profile • {} items • {} in view",
        library.active_name(),
        library.active_data().items.len(),
        lines.len()
    ));
}

pub unsafe fn tab_button_index(sender: id) -> usize {
    let tag: isize = msg_send![sender, tag];
    tag.max(0) as usize
}

pub unsafe fn select_tab(index: usize) {
    let index = index.min(TABS.len() - 1);
    set_default_string(settings::KEY_SELECTED_TAB, &format!("{}", index));
    refresh_main_with_controller_from_app();
}

/// `refresh_main` needs a controller pointer; fetch it from the app delegate.
unsafe fn refresh_main_with_controller_from_app() {
    let controller: id = msg_send![NSApp(), delegate];
    refresh_main(controller);
}

pub unsafe fn apply_appearance_to_all_windows() {
    let windows: id = msg_send![NSApp(), windows];
    if windows.is_null() {
        return;
    }
    let count: usize = msg_send![windows, count];
    for i in 0..count {
        let window: id = msg_send![windows, objectAtIndex: i];
        let content: id = msg_send![window, contentView];
        if !content.is_null() {
            apply_appearance_to(content);
        }
    }
}

pub unsafe fn saved_frame() -> NSRect {
    unsafe {
        if !Preferences::load().remember_frame {
            return NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT));
        }
        let x = get_default_float("frame.window.x", 0.0) as f64;
        let y = get_default_float("frame.window.y", 0.0) as f64;
        let w = get_default_float("frame.window.w", WIDTH as f32) as f64;
        let h = get_default_float("frame.window.h", HEIGHT as f32) as f64;
        if w < 200.0 || h < 200.0 {
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT))
        } else {
            NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
        }
    }
}

pub unsafe fn save_frame(window: id) {
    if !Preferences::load().remember_frame {
        return;
    }
    // Store the *content* size: `saved_frame` feeds it back as a content rect,
    // so saving the full frame would grow the window by a title bar per launch.
    let frame: NSRect = msg_send![window, frame];
    let content: NSRect = msg_send![window, contentRectForFrameRect: frame];
    set_default_float("frame.window.x", frame.origin.x as f32);
    set_default_float("frame.window.y", frame.origin.y as f32);
    set_default_float("frame.window.w", content.size.width as f32);
    set_default_float("frame.window.h", content.size.height as f32);
}

pub unsafe fn make_main_window(controller: id) -> id {
    let style = NSWindowStyleMask::NSTitledWindowMask
        | NSWindowStyleMask::NSClosableWindowMask
        | NSWindowStyleMask::NSMiniaturizableWindowMask
        | NSWindowStyleMask::NSResizableWindowMask;
    let window = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
        saved_frame(),
        style,
        NSBackingStoreBuffered,
        NO,
    );
    window.setTitle_(ns("SyTube Desktop"));
    window.setMinSize_(NSSize::new(760.0, 520.0));
    window.setDelegate_(controller);
    let _: () = msg_send![window, setTabbingMode: 2isize];
    let content = window.contentView();
    apply_appearance_to(content);

    content.addSubview_(label(
        NSRect::new(NSPoint::new(28.0, 612.0), NSSize::new(600.0, 40.0)),
        "SyTube Desktop",
        26.0,
        true,
    ));
    content.addSubview_(label(
        NSRect::new(NSPoint::new(28.0, 582.0), NSSize::new(900.0, 24.0)),
        "Local library • profiles • playlists • offline media • AVFoundation player",
        12.0,
        false,
    ));

    for (i, name) in TABS.iter().enumerate() {
        let b = button(
            NSRect::new(
                NSPoint::new(28.0 + i as f64 * 154.0, 540.0),
                NSSize::new(144.0, 30.0),
            ),
            name,
            controller,
            "selectTab:",
            i as isize,
            true,
        );
        let _: () = msg_send![b, setAutoresizingMask: 8u64];
        content.addSubview_(b);
    }

    let list = popup(
        NSRect::new(NSPoint::new(28.0, 494.0), NSSize::new(620.0, 30.0)),
        &[],
        0,
        controller,
        "selectionChanged:",
        LIST_TAG,
    );
    let _: () = msg_send![list, setAutoresizingMask: 2u64];
    content.addSubview_(list);
    content.addSubview_(button(
        NSRect::new(NSPoint::new(660.0, 492.0), NSSize::new(120.0, 32.0)),
        "Play",
        controller,
        "playSelected:",
        0,
        true,
    ));
    content.addSubview_(button(
        NSRect::new(NSPoint::new(790.0, 492.0), NSSize::new(142.0, 32.0)),
        "Add Video…",
        controller,
        "addVideo:",
        0,
        true,
    ));

    // Video surface.
    let surface: id = msg_send![class!(NSView), alloc];
    let surface: id = msg_send![surface, initWithFrame: NSRect::new(
        NSPoint::new(28.0, 300.0),
        NSSize::new(904.0, 180.0),
    )];
    let _: () = msg_send![surface, setWantsLayer: YES];
    let _: () = msg_send![surface, setTag: PLAYER_TAG];
    let _: () = msg_send![surface, setAutoresizingMask: 58u64];
    content.addSubview_(surface.autorelease());

    // Transport controls.
    content.addSubview_(button(
        NSRect::new(NSPoint::new(28.0, 262.0), NSSize::new(92.0, 30.0)),
        "Play/Pause",
        controller,
        "togglePlay:",
        0,
        true,
    ));
    content.addSubview_(slider(
        NSRect::new(NSPoint::new(130.0, 264.0), NSSize::new(540.0, 24.0)),
        0.0,
        1.0,
        0.0,
        controller,
        "seekChanged:",
        SEEK_TAG,
    ));
    let time = label(
        NSRect::new(NSPoint::new(682.0, 262.0), NSSize::new(110.0, 28.0)),
        "0:00 / 0:00",
        12.0,
        false,
    );
    let _: () = msg_send![time, setTag: TIME_TAG];
    content.addSubview_(time);
    content.addSubview_(popup(
        NSRect::new(NSPoint::new(800.0, 262.0), NSSize::new(132.0, 28.0)),
        &["0.5x", "1x", "1.25x", "1.5x", "2x"],
        1,
        controller,
        "speedChanged:",
        0,
    ));

    // Feature actions (two rows).
    let actions: [(&str, &str); 10] = [
        ("Save offline", "saveOffline:"),
        ("Watch later", "watchLater:"),
        ("New playlist", "newPlaylist:"),
        ("Add to playlist", "addToPlaylist:"),
        ("Add note…", "addNote:"),
        ("Subscribe", "subscribe:"),
        ("Sponsor segment…", "addSegment:"),
        ("DeArrow title…", "dearrow:"),
        ("Dislike", "dislike:"),
        ("Load subtitles…", "loadSubtitles:"),
    ];
    for (i, (title, action)) in actions.iter().enumerate() {
        let row = i / 5;
        let col = i % 5;
        let b = button(
            NSRect::new(
                NSPoint::new(28.0 + col as f64 * 184.0, 216.0 - row as f64 * 40.0),
                NSSize::new(174.0, 32.0),
            ),
            title,
            controller,
            action,
            0,
            true,
        );
        content.addSubview_(b);
    }

    let status = label(
        NSRect::new(NSPoint::new(28.0, 122.0), NSSize::new(904.0, 26.0)),
        "Ready",
        12.0,
        false,
    );
    let _: () = msg_send![status, setTag: STATUS_TAG];
    content.addSubview_(status);

    content.addSubview_(label(
        NSRect::new(NSPoint::new(28.0, 88.0), NSSize::new(904.0, 26.0)),
        &format!(
            "Updates from GitHub Releases — {}",
            updater::status().label()
        ),
        12.0,
        false,
    ));

    content.addSubview_(button(
        NSRect::new(NSPoint::new(700.0, 40.0), NSSize::new(232.0, 30.0)),
        "Preferences…",
        controller,
        "showSettings:",
        0,
        true,
    ));
    let update_button = button(
        NSRect::new(NSPoint::new(28.0, 40.0), NSSize::new(288.0, 30.0)),
        "Check for Updates (Coming Soon)",
        controller,
        "checkForUpdates:",
        0,
        false,
    );
    content.addSubview_(update_button);

    window.center();
    apply_appearance_to(content);
    window.makeKeyAndOrderFront_(nil);
    window
}

/// Build the Preferences window.
pub unsafe fn make_settings_window(controller: id) -> id {
    let style = NSWindowStyleMask::NSTitledWindowMask
        | NSWindowStyleMask::NSClosableWindowMask
        | NSWindowStyleMask::NSMiniaturizableWindowMask;
    let window = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(540.0, 600.0)),
        style,
        NSBackingStoreBuffered,
        NO,
    );
    window.setTitle_(ns("Preferences"));
    window.setDelegate_(controller);
    let _: () = msg_send![window, setTabbingMode: 2isize];
    let content = window.contentView();
    apply_appearance_to(content);
    let prefs = Preferences::load();

    content.addSubview_(label(
        NSRect::new(NSPoint::new(28.0, 540.0), NSSize::new(480.0, 34.0)),
        "Preferences",
        22.0,
        true,
    ));

    let rows: [(f64, &str, isize); 11] = [
        (494.0, "Appearance", settings::tag::APPEARANCE),
        (452.0, "Start screen", settings::tag::STARTUP_TAB),
        (410.0, "Default quality", settings::tag::QUALITY),
        (368.0, "SponsorBlock", settings::tag::SPONSORBLOCK),
        (326.0, "DeArrow", settings::tag::DEARROW),
        (284.0, "Return YouTube Dislike", settings::tag::RYD),
        (242.0, "Autoplay", settings::tag::AUTOPLAY),
        (200.0, "Caption size", settings::tag::CAPTION_SIZE),
        (158.0, "Sleep timer", settings::tag::SLEEP_TIMER),
        (116.0, "Language", settings::tag::LANGUAGE),
        (
            74.0,
            "Remember window position",
            settings::tag::REMEMBER_FRAME,
        ),
    ];
    for (y, title, tag) in rows {
        content.addSubview_(label(
            NSRect::new(NSPoint::new(28.0, y + 6.0), NSSize::new(230.0, 24.0)),
            title,
            13.0,
            false,
        ));
        let r = NSRect::new(NSPoint::new(272.0, y), NSSize::new(240.0, 30.0));
        let control = match tag {
            settings::tag::APPEARANCE => popup(
                r,
                &["System", "Light", "Dark"],
                settings::index_of_string(&["system", "light", "dark"], &prefs.appearance),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::STARTUP_TAB => popup(
                r,
                &TABS,
                settings::index_of_string(&TABS, &prefs.startup_tab),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::QUALITY => popup(
                r,
                &QUALITIES,
                settings::index_of_string(&QUALITIES, &prefs.quality),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::CAPTION_SIZE => popup(
                r,
                &CAPTION_SIZES,
                settings::index_of_string(&CAPTION_SIZES, &prefs.caption_size),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::SLEEP_TIMER => popup(
                r,
                &SLEEP_TIMERS,
                settings::index_of_string(&SLEEP_TIMERS, &prefs.sleep_timer),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::LANGUAGE => popup(
                r,
                &LANGUAGES,
                settings::index_of_string(&LANGUAGES, &prefs.language),
                controller,
                "controlChanged:",
                tag,
            ),
            settings::tag::SPONSORBLOCK => {
                checkbox(r, "Enabled", controller, tag, prefs.sponsor_block)
            }
            settings::tag::DEARROW => checkbox(r, "Enabled", controller, tag, prefs.de_arrow),
            settings::tag::RYD => checkbox(r, "Enabled", controller, tag, prefs.ryd),
            settings::tag::AUTOPLAY => checkbox(r, "Enabled", controller, tag, prefs.autoplay),
            _ => checkbox(r, "Enabled", controller, tag, prefs.remember_frame),
        };
        content.addSubview_(control);
    }

    content.addSubview_(button(
        NSRect::new(NSPoint::new(28.0, 24.0), NSSize::new(180.0, 30.0)),
        "Reset Preferences",
        controller,
        "resetPreferences:",
        0,
        true,
    ));
    content.addSubview_(button(
        NSRect::new(NSPoint::new(424.0, 24.0), NSSize::new(88.0, 30.0)),
        "Close",
        controller,
        "closeSettings:",
        0,
        true,
    ));

    window.center();
    window.makeKeyAndOrderFront_(nil);
    window
}

pub unsafe fn show_about() {
    let style = NSWindowStyleMask::NSTitledWindowMask | NSWindowStyleMask::NSClosableWindowMask;
    let window = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(380.0, 300.0)),
        style,
        NSBackingStoreBuffered,
        NO,
    );
    window.setTitle_(ns("About SyTube Desktop"));
    let _: () = msg_send![window, setTabbingMode: 2isize];
    let content = window.contentView();
    apply_appearance_to(content);

    let icon: id = msg_send![class!(NSImage), imageNamed: ns("AppIcon")];
    if !icon.is_null() {
        let view: id = msg_send![class!(NSImageView), alloc];
        let view: id = msg_send![view, initWithFrame: NSRect::new(NSPoint::new(150.0, 190.0), NSSize::new(80.0, 80.0))];
        let _: () = msg_send![view, setImage: icon];
        content.addSubview_(view.autorelease());
    }
    content.addSubview_(label(
        NSRect::new(NSPoint::new(20.0, 158.0), NSSize::new(340.0, 28.0)),
        "SyTube Desktop",
        20.0,
        true,
    ));
    content.addSubview_(label(
        NSRect::new(NSPoint::new(20.0, 128.0), NSSize::new(340.0, 22.0)),
        &format!(
            "Version {} — macOS Ventura+ universal",
            env!("CARGO_PKG_VERSION")
        ),
        12.0,
        false,
    ));
    content.addSubview_(label(
        NSRect::new(NSPoint::new(20.0, 82.0), NSSize::new(340.0, 44.0)),
        "Native library, profiles, playlists and AVFoundation playback. Only the GitHub Releases updater is coming soon.",
        12.0,
        false,
    ));
    content.addSubview_(button(
        NSRect::new(NSPoint::new(268.0, 24.0), NSSize::new(92.0, 28.0)),
        "OK",
        nil,
        "performClose:",
        0,
        true,
    ));
    let _: () = msg_send![window, makeKeyAndOrderFront: nil];
}

pub unsafe fn window_will_close(window: id) {
    let title: id = msg_send![window, title];
    if let Some(title) = crate::util::string_from_ns(title) {
        if title == "SyTube Desktop" {
            save_frame(window);
        }
    }
    let _: () = msg_send![crate::util::defaults(), synchronize];
}

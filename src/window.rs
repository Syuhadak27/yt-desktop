//! Native windows: main shell, Preferences and About.

use crate::settings::{self, Preferences, QUALITIES, TABS};
use crate::updater;
use crate::util::{
    apply_appearance_to, get_default_float, get_default_string, ns, set_default_float,
    set_default_string,
};
use cocoa::appkit::{
    NSApp, NSBackingStoreBuffered, NSBezelStyle, NSButton, NSPoint, NSRect, NSSize, NSView,
    NSWindow, NSWindowStyleMask,
};
use cocoa::base::{id, nil, selector, NO, YES};
use cocoa::foundation::{NSAutoreleasePool, NSUserDefaults};
use objc::{class, msg_send, sel, sel_impl};

const WIDTH: f64 = 960.0;
const HEIGHT: f64 = 600.0;
const BODY_TAG: isize = 50;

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
    let _: () = msg_send![tf, setLineBreakMode: 0usize]; // word wrap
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
    let b = NSButton::alloc(nil).initWithFrame_(rect);
    b.setTitle_(ns(title));
    b.setBezelStyle_(NSBezelStyle::NSRoundedBezelStyle);
    b.setTarget_(target);
    b.setAction_(selector(action));
    let _: () = msg_send![b, setTag: tag];
    let _: () = msg_send![b, setEnabled: if enabled { YES } else { NO }];
    b.autorelease()
}

unsafe fn checkbox(rect: NSRect, title: &str, target: id, tag: isize, on: bool) -> id {
    let b = NSButton::alloc(nil).initWithFrame_(rect);
    b.setTitle_(ns(title));
    b.setTarget_(target);
    b.setAction_(selector("controlChanged:"));
    // NSSwitchButton; cocoa 0.26 has no NSButtonType enum.
    let _: () = msg_send![b, setButtonType: 3isize];
    let _: () = msg_send![b, setTag: tag];
    let _: () = msg_send![b, setState: settings::checkbox_state(on)];
    b.autorelease()
}

unsafe fn popup(rect: NSRect, options: &[&str], selected: isize, target: id, tag: isize) -> id {
    let p: id = msg_send![class!(NSPopUpButton), alloc];
    let p: id = msg_send![p, initWithFrame: rect pullsDown: NO];
    for option in options {
        let _: () = msg_send![p, addItemWithTitle: ns(option)];
    }
    let _: () = msg_send![p, selectItemAtIndex: selected];
    let _: () = msg_send![p, setTarget: target];
    let _: () = msg_send![p, setAction: selector("controlChanged:")];
    let _: () = msg_send![p, setTag: tag];
    p.autorelease()
}

fn tab_content(index: usize) -> &'static str {
    match index {
        0 => "HOME\n\nThe reference app builds a personalised Home feed from your account, or from what you watch when signed out. It supports shelves, continuation loading, refresh and 'not interested' feedback.\n\nDesktop port: the feed and player backend are not part of this shell yet (coming soon). The window system, menu bar, shortcuts and preferences you are using now are fully native.",
        1 => "SUBSCRIPTIONS\n\nSigned-in accounts get a subscription grid with infinite continuation and channel tabs. The reference keeps long channel names on one line and skips Shorts entirely.\n\nDesktop port: account sign-in and feeds are planned; this screen is a placeholder for the coming-soon backend.",
        2 => "HISTORY\n\nWatch history is stored per account, can be cleared, and can be paused. Search history has its own switch and clear action in the reference Settings.\n\nDesktop port: history storage is not implemented in this build. Preferences only keep the window frame, theme and basic playback choices.",
        _ => "PLAYLISTS\n\nPlaylists support Play all, Shuffle, Save to playlist, New playlist and a queue with 'Playing from…' context.\n\nDesktop port: playlist management is part of the coming-soon media layer. No media files or URLs are read by this application.",
    }
}

/// Update the content label of the key window after a tab switch.
pub unsafe fn update_key_window_tab(index: usize) {
    let window: id = msg_send![NSApp(), keyWindow];
    if window.is_null() {
        return;
    }
    let content: id = msg_send![window, contentView];
    if content.is_null() {
        return;
    }
    let body: id = msg_send![content, viewWithTag: BODY_TAG];
    if !body.is_null() {
        let _: () = msg_send![body, setStringValue: ns(tab_content(index))];
    }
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

fn saved_frame() -> NSRect {
    unsafe {
        let prefs = Preferences::load();
        if !prefs.remember_frame {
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
    let frame: NSRect = msg_send![window, frame];
    set_default_float("frame.window.x", frame.origin.x as f32);
    set_default_float("frame.window.y", frame.origin.y as f32);
    set_default_float("frame.window.w", frame.size.width as f32);
    set_default_float("frame.window.h", frame.size.height as f32);
}

/// Create (or re-open) the main shell window.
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
    window.setMinSize_(NSSize::new(720.0, 460.0));
    window.setDelegate_(controller);
    let _: () = msg_send![window, setTabbingMode: 2isize]; // disallowed
    apply_appearance_to(window.contentView());

    let content = window.contentView();
    let tab = TABS
        .iter()
        .position(|t| *t == get_default_string(settings::KEY_SELECTED_TAB, "Home"))
        .unwrap_or(0);

    let header = label(
        NSRect::new(NSPoint::new(32.0, 520.0), NSSize::new(700.0, 44.0)),
        "SyTube Desktop",
        28.0,
        true,
    );
    let _: () = msg_send![header, setAutoresizingMask: 10u64]; // width + top
    content.addSubview_(header);

    let subtitle = label(
        NSRect::new(NSPoint::new(32.0, 488.0), NSSize::new(880.0, 26.0)),
        "Native macOS shell built from the SyTube / NewTube reference • v0.1.0",
        13.0,
        false,
    );
    let _: () = msg_send![subtitle, setAutoresizingMask: 10u64];
    content.addSubview_(subtitle);

    for (i, name) in TABS.iter().enumerate() {
        let b = button(
            NSRect::new(
                NSPoint::new(32.0 + i as f64 * 158.0, 440.0),
                NSSize::new(148.0, 32.0),
            ),
            name,
            controller,
            "selectTab:",
            i as isize,
            true,
        );
        let _: () = msg_send![b, setAutoresizingMask: 8u64]; // top anchored
        content.addSubview_(b);
    }

    let body = label(
        NSRect::new(NSPoint::new(32.0, 118.0), NSSize::new(896.0, 300.0)),
        tab_content(tab),
        14.0,
        false,
    );
    let _: () = msg_send![body, setTag: BODY_TAG];
    let _: () = msg_send![body, setAutoresizingMask: 58u64]; // width + height + top
    content.addSubview_(body);

    let footer = label(
        NSRect::new(NSPoint::new(32.0, 76.0), NSSize::new(896.0, 26.0)),
        &format!(
            "Updates from GitHub Releases — {}",
            updater::status().label()
        ),
        12.0,
        false,
    );
    let _: () = msg_send![footer, setAutoresizingMask: 10u64];
    content.addSubview_(footer);

    let prefs_button = button(
        NSRect::new(NSPoint::new(752.0, 28.0), NSSize::new(176.0, 30.0)),
        "Preferences…",
        controller,
        "showSettings:",
        0,
        true,
    );
    let _: () = msg_send![prefs_button, setAutoresizingMask: 1u64]; // left anchored
    content.addSubview_(prefs_button);

    let update_button = button(
        NSRect::new(NSPoint::new(452.0, 28.0), NSSize::new(288.0, 30.0)),
        "Check for Updates (Coming Soon)",
        controller,
        "checkForUpdates:",
        0,
        false,
    );
    let _: () = msg_send![update_button, setAutoresizingMask: 1u64];
    content.addSubview_(update_button);

    window.center();
    apply_appearance_to(content);
    window.makeKeyAndOrderFront_(nil);
    window
}

/// Build the Preferences window. The controller keeps the only strong
/// reference in its `_settingsWindow` ivar.
pub unsafe fn make_settings_window(controller: id) -> id {
    let style = NSWindowStyleMask::NSTitledWindowMask
        | NSWindowStyleMask::NSClosableWindowMask
        | NSWindowStyleMask::NSMiniaturizableWindowMask;
    let window = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(520.0, 500.0)),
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
        NSRect::new(NSPoint::new(28.0, 440.0), NSSize::new(460.0, 34.0)),
        "Preferences",
        22.0,
        true,
    ));

    let rows: [(f64, &str, isize); 6] = [
        (388.0, "Appearance", settings::tag::APPEARANCE),
        (338.0, "Start screen", settings::tag::STARTUP_TAB),
        (288.0, "Default quality", settings::tag::QUALITY),
        (238.0, "SponsorBlock", settings::tag::SPONSORBLOCK),
        (198.0, "DeArrow", settings::tag::DEARROW),
        (
            158.0,
            "Remember window position",
            settings::tag::REMEMBER_FRAME,
        ),
    ];
    for (y, title, tag) in rows {
        content.addSubview_(label(
            NSRect::new(NSPoint::new(28.0, y + 6.0), NSSize::new(220.0, 24.0)),
            title,
            13.0,
            false,
        ));
        let control_rect = NSRect::new(NSPoint::new(268.0, y), NSSize::new(224.0, 30.0));
        let control = match tag {
            settings::tag::APPEARANCE => popup(
                control_rect,
                &["System", "Light", "Dark"],
                settings::index_of_string(&["system", "light", "dark"], &prefs.appearance),
                controller,
                tag,
            ),
            settings::tag::STARTUP_TAB => popup(
                control_rect,
                &TABS,
                settings::index_of_string(&TABS, &prefs.startup_tab),
                controller,
                tag,
            ),
            settings::tag::QUALITY => popup(
                control_rect,
                &QUALITIES,
                settings::index_of_string(&QUALITIES, &prefs.quality),
                controller,
                tag,
            ),
            settings::tag::SPONSORBLOCK => checkbox(
                control_rect,
                "Enabled",
                controller,
                tag,
                prefs.sponsor_block,
            ),
            settings::tag::DEARROW => {
                checkbox(control_rect, "Enabled", controller, tag, prefs.de_arrow)
            }
            _ => checkbox(
                control_rect,
                "Enabled",
                controller,
                tag,
                prefs.remember_frame,
            ),
        };
        content.addSubview_(control);
    }

    content.addSubview_(label(
        NSRect::new(NSPoint::new(28.0, 112.0), NSSize::new(460.0, 22.0)),
        "Updates from GitHub Releases",
        13.0,
        false,
    ));
    content.addSubview_(button(
        NSRect::new(NSPoint::new(268.0, 108.0), NSSize::new(224.0, 28.0)),
        updater::status().label(),
        controller,
        "checkForUpdates:",
        0,
        false,
    ));

    content.addSubview_(button(
        NSRect::new(NSPoint::new(28.0, 44.0), NSSize::new(170.0, 30.0)),
        "Reset Preferences",
        controller,
        "resetPreferences:",
        0,
        true,
    ));
    content.addSubview_(button(
        NSRect::new(NSPoint::new(374.0, 44.0), NSSize::new(118.0, 30.0)),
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

/// Custom About panel (uses `NSImage name: "AppIcon"` when bundled).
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
            "Version {} ({}), macOS universal",
            env!("CARGO_PKG_VERSION"),
            "1"
        ),
        12.0,
        false,
    ));
    content.addSubview_(label(
        NSRect::new(NSPoint::new(20.0, 82.0), NSSize::new(340.0, 44.0)),
        "A native desktop shell inspired by the SyTube / NewTube reference app. Media features are coming soon.",
        12.0,
        false,
    ));
    let ok = button(
        NSRect::new(NSPoint::new(268.0, 24.0), NSSize::new(92.0, 28.0)),
        "OK",
        nil,
        "performClose:",
        0,
        true,
    );
    content.addSubview_(ok);
    let _: () = msg_send![window, makeKeyAndOrderFront: nil];
}

/// Save a frame from a window delegate callback.
pub unsafe fn window_will_close(window: id) {
    // Only main windows contribute to the saved frame; Preferences and About
    // use the same delegate and must not overwrite it.
    let title: id = msg_send![window, title];
    if let Some(title) = crate::util::string_from_ns(title) {
        if title == "SyTube Desktop" {
            save_frame(window);
        }
    }
    let defaults = NSUserDefaults::standardUserDefaults();
    let _: () = msg_send![defaults, synchronize];
}

/// Keep the selected tab in sync with the menu and remember it for next launch.
pub unsafe fn select_tab(index: usize) {
    let index = index.min(TABS.len() - 1);
    set_default_string(settings::KEY_SELECTED_TAB, TABS[index]);
    update_key_window_tab(index);
}

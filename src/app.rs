//! Rust-backed NSObject controller: app delegate, menu target and window delegate.

use crate::settings::{self, Preferences};
use crate::updater;
use crate::util::{get_default_string, ns, set_default_string};
use crate::window;
use cocoa::appkit::{
    NSApp, NSApplication, NSApplicationActivateIgnoringOtherApps,
    NSApplicationActivationPolicyRegular, NSRunningApplication,
};
use cocoa::base::{id, nil, NO, YES};
use objc::declare::ClassDecl;
use objc::runtime::{Object, Sel, BOOL};
use objc::{class, msg_send, sel, sel_impl};

type Method = extern "C" fn(&Object, Sel, id);

unsafe fn controller_from(this: &Object) -> id {
    this as *const Object as id
}

extern "C" fn did_finish_launching(this: &Object, _cmd: Sel, _notification: id) {
    unsafe {
        let controller = controller_from(this);
        crate::menu::build(controller);
        window::apply_appearance_to_all_windows();
        let prefs = Preferences::load();
        let tab = settings::TABS
            .iter()
            .position(|t| *t == prefs.startup_tab)
            .unwrap_or(0);
        crate::util::set_default_string(settings::KEY_SELECTED_TAB, settings::TABS[tab]);
        window::make_main_window(controller);
        let running = NSRunningApplication::currentApplication(nil);
        running.activateWithOptions_(NSApplicationActivateIgnoringOtherApps);
    }
}

extern "C" fn should_terminate_after_last_window(_this: &Object, _cmd: Sel, _sender: id) -> BOOL {
    YES
}

extern "C" fn new_window(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        window::make_main_window(controller_from(this));
    }
}

extern "C" fn show_settings(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let existing: id = *(*controller).get_ivar::<id>("_settingsWindow");
        if existing.is_null() {
            let w = window::make_settings_window(controller);
            *(*controller).get_mut_ivar::<id>("_settingsWindow") = w;
        } else {
            let _: () = msg_send![existing, makeKeyAndOrderFront: nil];
        }
    }
}

extern "C" fn close_settings(this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let controller = controller_from(this);
        let w: id = msg_send![sender, window];
        if !w.is_null() {
            // Programmatically created NSWindows are released on close.
            let _: () = msg_send![w, close];
        }
        *(*controller).get_mut_ivar::<id>("_settingsWindow") = nil;
    }
}

extern "C" fn reset_preferences(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let existing: id = *(*controller).get_ivar::<id>("_settingsWindow");
        if !existing.is_null() {
            let _: () = msg_send![existing, close];
        }
        *(*controller).get_mut_ivar::<id>("_settingsWindow") = nil;
        Preferences::reset();
        let w = window::make_settings_window(controller);
        *(*controller).get_mut_ivar::<id>("_settingsWindow") = w;
        window::apply_appearance_to_all_windows();
    }
}

extern "C" fn select_tab(_this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let tag: isize = msg_send![sender, tag];
        window::select_tab(tag.max(0) as usize);
    }
}

extern "C" fn toggle_theme(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let current = get_default_string(settings::KEY_APPEARANCE, "system");
        let next = if current == "dark" { "light" } else { "dark" };
        set_default_string(settings::KEY_APPEARANCE, next);
        window::apply_appearance_to_all_windows();
    }
}

extern "C" fn control_changed(_this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let tag: isize = msg_send![sender, tag];
        settings::control_changed(tag, sender);
        if tag == settings::tag::APPEARANCE {
            window::apply_appearance_to_all_windows();
        }
    }
}

extern "C" fn check_for_updates(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let alert: id = msg_send![class!(NSAlert), alloc];
        let alert: id = msg_send![alert, init];
        let _: () = msg_send![alert, setMessageText: ns("Updates — Coming Soon")];
        let _: () = msg_send![alert, setInformativeText: ns(updater::UpdateStatus::explanation())];
        let _: () = msg_send![alert, addButtonWithTitle: ns("OK")];
        let _: isize = msg_send![alert, runModal];
        let _: () = msg_send![alert, release];
    }
}

extern "C" fn open_github(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        open_url("https://github.com/Syuhadak27/SyTube");
    }
}

extern "C" fn open_releases(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        open_url(updater::RELEASES_URL);
    }
}

unsafe fn open_url(url: &str) {
    let url: id = msg_send![class!(NSURL), URLWithString: ns(url)];
    let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
    let ok: BOOL = msg_send![workspace, openURL: url];
    let _ = ok != NO;
}

extern "C" fn show_about(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        window::show_about();
    }
}

extern "C" fn window_will_close(this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let title: id = msg_send![sender, title];
        if let Some(title) = crate::util::string_from_ns(title) {
            // The red close button must clear the ivar so Preferences can be
            // opened again later.
            if title == "Preferences" {
                *(*controller_from(this)).get_mut_ivar::<id>("_settingsWindow") = nil;
            }
        }
        window::window_will_close(sender);
    }
}

/// Register the controller class and return one retained instance.
pub unsafe fn make_controller() -> id {
    let mut decl = ClassDecl::new("YTAppController", class!(NSObject))
        .expect("YTAppController class must not already exist");
    decl.add_ivar::<id>("_settingsWindow");

    decl.add_method(
        sel!(applicationDidFinishLaunching:),
        did_finish_launching as Method,
    );
    decl.add_method(
        sel!(applicationShouldTerminateAfterLastWindowClosed:),
        should_terminate_after_last_window as extern "C" fn(&Object, Sel, id) -> BOOL,
    );
    decl.add_method(sel!(newWindow:), new_window as Method);
    decl.add_method(sel!(showSettings:), show_settings as Method);
    decl.add_method(sel!(closeSettings:), close_settings as Method);
    decl.add_method(sel!(resetPreferences:), reset_preferences as Method);
    decl.add_method(sel!(selectTab:), select_tab as Method);
    decl.add_method(sel!(toggleTheme:), toggle_theme as Method);
    decl.add_method(sel!(controlChanged:), control_changed as Method);
    decl.add_method(sel!(checkForUpdates:), check_for_updates as Method);
    decl.add_method(sel!(openGitHub:), open_github as Method);
    decl.add_method(sel!(openReleases:), open_releases as Method);
    decl.add_method(sel!(showAbout:), show_about as Method);
    decl.add_method(sel!(windowWillClose:), window_will_close as Method);

    let cls = decl.register();
    let controller: id = msg_send![cls, new];
    let _: id = msg_send![controller, retain];
    controller
}

/// Install the controller as the application delegate.
pub unsafe fn install(controller: id) {
    let app = NSApp();
    app.setActivationPolicy_(NSApplicationActivationPolicyRegular);
    let _: () = msg_send![app, setDelegate: controller];
}

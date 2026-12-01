//! Rust-backed NSObject controller: app delegate, menu target, window delegate
//! and the action handlers for the library and player.

use crate::library::{Library, Segment};
use crate::player::Player;
use crate::settings::{self, Preferences};
use crate::updater;
use crate::util::{get_default_string, ns, set_default_string, string_from_ns};
use crate::window;
use cocoa::appkit::{
    NSApp, NSApplication, NSApplicationActivateIgnoringOtherApps,
    NSApplicationActivationPolicyRegular, NSRunningApplication,
};
use cocoa::base::{id, nil, selector, NO, YES};
use cocoa::foundation::{NSPoint, NSRect, NSSize};
use objc::declare::ClassDecl;
use objc::runtime::{Object, Sel, BOOL};
use objc::{class, msg_send, sel, sel_impl};

type Method = extern "C" fn(&Object, Sel, id);

unsafe fn controller_from(this: &Object) -> id {
    this as *const Object as id
}

unsafe fn player_ptr(controller: id) -> *mut Player {
    *(*controller).get_ivar::<usize>("_player") as *mut Player
}

unsafe fn current_video_id(controller: id) -> Option<String> {
    let ptr = *(*controller).get_ivar::<usize>("_list");
    if ptr == 0 {
        return None;
    }
    let list = &*(ptr as *const Vec<String>);
    list.get(window::selected_index()).cloned()
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

unsafe fn prompt(title: &str, default: &str) -> Option<String> {
    let alert: id = msg_send![class!(NSAlert), alloc];
    let alert: id = msg_send![alert, init];
    let _: () = msg_send![alert, setMessageText: ns(title)];
    let field: id = msg_send![class!(NSTextField), alloc];
    let field: id = msg_send![field, initWithFrame: NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(300.0, 24.0),
    )];
    let _: () = msg_send![field, setStringValue: ns(default)];
    let _: () = msg_send![alert, setAccessoryView: field];
    let _: () = msg_send![alert, addButtonWithTitle: ns("OK")];
    let _: () = msg_send![alert, addButtonWithTitle: ns("Cancel")];
    let result: isize = msg_send![alert, runModal];
    if result == 1000 {
        string_from_ns(msg_send![field, stringValue])
    } else {
        None
    }
}

unsafe fn choose_file() -> Option<String> {
    let panel: id = msg_send![class!(NSOpenPanel), openPanel];
    let _: () = msg_send![panel, setCanChooseFiles: YES];
    let _: () = msg_send![panel, setCanChooseDirectories: NO];
    let _: () = msg_send![panel, setAllowsMultipleSelection: NO];
    let result: isize = msg_send![panel, runModal];
    if result != 1 {
        return None;
    }
    let urls: id = msg_send![panel, URLs];
    let url: id = msg_send![urls, objectAtIndex: 0usize];
    string_from_ns(msg_send![url, path])
}

extern "C" fn did_finish_launching(this: &Object, _cmd: Sel, _notification: id) {
    unsafe {
        let controller = controller_from(this);
        crate::menu::build(controller);
        let prefs = Preferences::load();
        let tab = tab_index_from_name(&prefs.startup_tab);
        set_default_string(settings::KEY_SELECTED_TAB, &format!("{}", tab));
        let window = window::make_main_window(controller);
        let surface = window::player_container();
        let bounds: NSRect = msg_send![surface, bounds];
        let player = Box::new(Player::new(surface, bounds));
        *(*controller).get_mut_ivar::<usize>("_player") = Box::into_raw(player) as usize;
        let _: id = msg_send![
            class!(NSTimer),
            scheduledTimerWithTimeInterval: 0.25f64
            target: controller
            selector: selector("playerTick:")
            userInfo: nil
            repeats: YES
        ];
        window::apply_appearance_to_all_windows();
        window::refresh_main(controller);
        window::set_status(&format!("Welcome — {}", window_title_hint(window)));
        let running = NSRunningApplication::currentApplication(nil);
        running.activateWithOptions_(NSApplicationActivateIgnoringOtherApps);
    }
}

unsafe fn window_title_hint(_window: id) -> &'static str {
    "add a video to begin"
}

fn tab_index_from_name(name: &str) -> usize {
    settings::TABS.iter().position(|t| *t == name).unwrap_or(0)
}

extern "C" fn should_terminate_after_last_window(_this: &Object, _cmd: Sel, _sender: id) -> BOOL {
    YES
}

extern "C" fn new_window(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        window::make_main_window(controller_from(this));
        window::refresh_main(controller_from(this));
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

extern "C" fn select_tab(this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let index = window::tab_button_index(sender);
        window::select_tab(index);
        window::refresh_main(controller_from(this));
    }
}

extern "C" fn selection_changed(_this: &Object, _cmd: Sel, _sender: id) {}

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

extern "C" fn play_selected(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            window::set_status("No video selected");
            return;
        };
        let mut library = Library::load();
        let Some(item) = library.find(&id).cloned() else {
            window::set_status("Item not found");
            return;
        };
        let ptr = player_ptr(controller);
        if ptr.is_null() {
            return;
        }
        (*ptr).attach_to(window::player_container());
        let ok = (*ptr).load(&item.path);
        if !ok {
            window::set_status("Could not open media file");
            return;
        }
        (*ptr).set_rate(1.0);
        library.record_play(&id);
        library.load_srt(&id, None);
        library.save();
        let title = library.display_title(&item);
        let window = window::active_window();
        if !window.is_null() {
            let _: () = msg_send![window, setTitle: ns(&title)];
        }
        window::set_status(&format!("Playing: {}", title));
    }
}

extern "C" fn toggle_play(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let ptr = player_ptr(controller_from(this));
        if !ptr.is_null() {
            (*ptr).toggle();
        }
    }
}

extern "C" fn seek_changed(this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let ptr = player_ptr(controller_from(this));
        if ptr.is_null() {
            return;
        }
        let value: f64 = msg_send![sender, doubleValue];
        (*ptr).seek(value);
    }
}

extern "C" fn speed_changed(this: &Object, _cmd: Sel, sender: id) {
    unsafe {
        let index: isize = msg_send![sender, indexOfSelectedItem];
        let rates = [0.5f32, 1.0, 1.25, 1.5, 2.0];
        let rate = rates.get(index.max(0) as usize).copied().unwrap_or(1.0);
        let ptr = player_ptr(controller_from(this));
        if !ptr.is_null() {
            (*ptr).set_rate(rate);
        }
        window::set_status(&format!("Playback speed {}x", rate));
    }
}

extern "C" fn player_tick(this: &Object, _cmd: Sel, _timer: id) {
    unsafe {
        let controller = controller_from(this);
        let ptr = player_ptr(controller);
        if ptr.is_null() {
            return;
        }
        let t = (*ptr).time();
        let duration = (*ptr).duration();
        window::set_time_label(&format!("{} / {}", clock(t), clock(duration)));
        window::set_seek_value(t, duration);
        if let Some(id) = current_video_id(controller) {
            let library = Library::load();
            if let Some(cues) = library.active_data().captions.get(&id) {
                (*ptr).update_subtitle(cues);
            }
        }
    }
}

extern "C" fn add_video(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(path) = choose_file() else { return };
        let mut library = Library::load();
        let id = library.add_media(&path);
        let title = library.display_title(library.find(&id).unwrap());
        window::refresh_main(controller);
        window::set_status(&format!("Added: {}", title));
    }
}

extern "C" fn save_offline(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let mut library = Library::load();
        let saved = library.toggle_offline(&id);
        window::refresh_main(controller);
        window::set_status(if saved {
            "Saved for offline use"
        } else {
            "Offline copy removed"
        });
    }
}

extern "C" fn watch_later(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let mut library = Library::load();
        library.toggle_watch_later(&id);
        window::refresh_main(controller);
        window::set_status("Watch later updated");
    }
}

extern "C" fn new_playlist(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(name) = prompt("New playlist name", "My playlist") else {
            return;
        };
        let mut library = Library::load();
        library.create_playlist(name.clone());
        window::refresh_main(controller);
        window::set_status(&format!("Playlist created: {}", name));
    }
}

extern "C" fn add_to_playlist(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let Some(name) = prompt("Add to playlist", "My playlist") else {
            return;
        };
        let mut library = Library::load();
        let playlist_id = library
            .active_data()
            .playlists
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.id.clone())
            .unwrap_or_else(|| library.create_playlist(name.clone()));
        library.add_to_playlist(&playlist_id, &id);
        window::refresh_main(controller);
        window::set_status(&format!("Added to {}", name));
    }
}

extern "C" fn add_note(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let Some(text) = prompt("New comment / note", "") else {
            return;
        };
        let mut library = Library::load();
        library.add_note(&id, text);
        window::set_status("Comment saved");
    }
}

extern "C" fn subscribe(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let mut library = Library::load();
        let channel = library
            .find(&id)
            .map(|i| i.channel.clone())
            .unwrap_or_default();
        library.toggle_subscription(&channel);
        window::refresh_main(controller);
        window::set_status(format!("Subscriptions updated: {}", channel).as_str());
    }
}

extern "C" fn add_segment(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let Some(text) = prompt("Sponsor segment: START-END CATEGORY", "30-45 sponsor") else {
            return;
        };
        let mut parts = text.split_whitespace();
        let range = parts.next().unwrap_or("");
        let category = parts.next().unwrap_or("sponsor").to_owned();
        let mut bounds = range.split('-');
        let start: f64 = bounds.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let end: f64 = bounds
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(start + 1.0);
        let mut library = Library::load();
        library
            .active_data_mut()
            .sponsor
            .entry(id)
            .or_default()
            .push(Segment {
                start,
                end,
                category,
            });
        library.save();
        window::set_status("SponsorBlock segment saved (local)");
    }
}

extern "C" fn dearrow(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let Some(title) = prompt("DeArrow — better title", "Better title") else {
            return;
        };
        let mut library = Library::load();
        library.active_data_mut().titles.insert(id, title);
        library.save();
        window::refresh_main(controller);
        window::set_status("Title updated");
    }
}

extern "C" fn dislike(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let mut library = Library::load();
        let data = library.active_data_mut();
        let count = data.dislikes.entry(id.clone()).or_insert(0);
        *count += 1;
        let value = *count;
        library.save();
        window::refresh_main(controller);
        window::set_status(&format!("Dislike recorded ({})", value));
    }
}

extern "C" fn load_subtitles(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(id) = current_video_id(controller) else {
            return;
        };
        let Some(path) = choose_file() else { return };
        let mut library = Library::load();
        library.load_srt(&id, Some(&path));
        library.save();
        window::set_status("Subtitles loaded");
    }
}

extern "C" fn mini_player(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let window = window::active_window();
        if window.is_null() {
            return;
        }
        let level: isize = msg_send![window, level];
        if level == 0 {
            window::save_frame(window);
            let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 300.0));
            let _: () = msg_send![window, setFrame: frame display: YES animate: YES];
            let _: () = msg_send![window, setLevel: 3isize];
            window::set_status("Mini player — press again to restore");
        } else {
            let _: () = msg_send![window, setLevel: 0isize];
            let _: () =
                msg_send![window, setFrame: window::saved_frame() display: YES animate: YES];
            window::set_status("Window restored");
        }
    }
}

extern "C" fn fullscreen(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let window = window::active_window();
        if !window.is_null() {
            let _: () = msg_send![window, toggleFullScreen: nil];
        }
    }
}

extern "C" fn next_video(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let index = window::selected_index() + 1;
        window::select_index(index);
        play_selected(&*controller, _cmd, _sender);
    }
}

extern "C" fn previous_video(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let index = window::selected_index().saturating_sub(1);
        window::select_index(index);
        play_selected(&*controller, _cmd, _sender);
    }
}

extern "C" fn search_library(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(query) = prompt(
            "Search library",
            &get_default_string(settings::KEY_SEARCH_QUERY, ""),
        ) else {
            return;
        };
        set_default_string(settings::KEY_SEARCH_QUERY, &query);
        set_default_string(settings::KEY_SELECTED_TAB, "5");
        window::refresh_main(controller);
        window::set_status(&format!("Search: {}", query));
    }
}

extern "C" fn switch_profile(this: &Object, _cmd: Sel, _sender: id) {
    unsafe {
        let controller = controller_from(this);
        let Some(name) = prompt(
            "Profile name (switch or create)",
            &Library::load().active_name(),
        ) else {
            return;
        };
        let mut library = Library::load();
        if let Some(profile) = library.profiles.iter().find(|p| p.name == name).cloned() {
            library.switch_profile(&profile.id);
        } else {
            library.add_profile(name.clone());
        }
        library.save();
        window::refresh_main(controller);
        window::set_status(&format!("Profile: {}", name));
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
    }
}

extern "C" fn open_github(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe { open_url("https://github.com/Syuhadak27/SyTube") }
}

extern "C" fn open_releases(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe { open_url(updater::RELEASES_URL) }
}

unsafe fn open_url(url: &str) {
    let url: id = msg_send![class!(NSURL), URLWithString: ns(url)];
    let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
    let ok: BOOL = msg_send![workspace, openURL: url];
    let _ = ok != NO;
}

extern "C" fn show_about(_this: &Object, _cmd: Sel, _sender: id) {
    unsafe { window::show_about() }
}

extern "C" fn window_will_close(this: &Object, _cmd: Sel, notification: id) {
    unsafe {
        // The delegate receives an NSNotification; the window is its `object`.
        let closing: id = msg_send![notification, object];
        if closing.is_null() {
            return;
        }
        let title: id = msg_send![closing, title];
        if let Some(title) = string_from_ns(title) {
            if title == "Preferences" {
                *(*controller_from(this)).get_mut_ivar::<id>("_settingsWindow") = nil;
            }
        }
        window::window_will_close(closing);
    }
}

pub unsafe fn make_controller() -> id {
    let mut decl = ClassDecl::new("YTAppController", class!(NSObject))
        .expect("YTAppController class must not already exist");
    decl.add_ivar::<id>("_settingsWindow");
    decl.add_ivar::<usize>("_player");
    decl.add_ivar::<usize>("_list");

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
    decl.add_method(sel!(selectionChanged:), selection_changed as Method);
    decl.add_method(sel!(toggleTheme:), toggle_theme as Method);
    decl.add_method(sel!(controlChanged:), control_changed as Method);
    decl.add_method(sel!(checkForUpdates:), check_for_updates as Method);
    decl.add_method(sel!(openGitHub:), open_github as Method);
    decl.add_method(sel!(openReleases:), open_releases as Method);
    decl.add_method(sel!(showAbout:), show_about as Method);
    decl.add_method(sel!(windowWillClose:), window_will_close as Method);
    decl.add_method(sel!(playSelected:), play_selected as Method);
    decl.add_method(sel!(togglePlay:), toggle_play as Method);
    decl.add_method(sel!(seekChanged:), seek_changed as Method);
    decl.add_method(sel!(speedChanged:), speed_changed as Method);
    decl.add_method(sel!(playerTick:), player_tick as Method);
    decl.add_method(sel!(addVideo:), add_video as Method);
    decl.add_method(sel!(saveOffline:), save_offline as Method);
    decl.add_method(sel!(watchLater:), watch_later as Method);
    decl.add_method(sel!(newPlaylist:), new_playlist as Method);
    decl.add_method(sel!(addToPlaylist:), add_to_playlist as Method);
    decl.add_method(sel!(addNote:), add_note as Method);
    decl.add_method(sel!(subscribe:), subscribe as Method);
    decl.add_method(sel!(addSegment:), add_segment as Method);
    decl.add_method(sel!(dearrow:), dearrow as Method);
    decl.add_method(sel!(dislike:), dislike as Method);
    decl.add_method(sel!(loadSubtitles:), load_subtitles as Method);
    decl.add_method(sel!(miniPlayer:), mini_player as Method);
    decl.add_method(sel!(fullscreen:), fullscreen as Method);
    decl.add_method(sel!(nextVideo:), next_video as Method);
    decl.add_method(sel!(previousVideo:), previous_video as Method);
    decl.add_method(sel!(searchLibrary:), search_library as Method);
    decl.add_method(sel!(switchProfile:), switch_profile as Method);

    let cls = decl.register();
    let controller: id = msg_send![cls, new];
    let _: id = msg_send![controller, retain];
    controller
}

pub unsafe fn install(controller: id) {
    let app = NSApp();
    app.setActivationPolicy_(NSApplicationActivationPolicyRegular);
    let _: () = msg_send![app, setDelegate: controller];
}

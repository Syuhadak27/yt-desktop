//! The native macOS menu bar.

use crate::util::ns;
use cocoa::appkit::{NSApp, NSApplication, NSMenu, NSMenuItem};
use cocoa::base::{id, nil, selector, NO, SEL};
use cocoa::foundation::NSAutoreleasePool;
use objc::{msg_send, sel, sel_impl};

const CMD: u64 = 1 << 20;
const SHIFT: u64 = 1 << 17;
const OPTION: u64 = 1 << 19;

unsafe fn item(
    menu: id,
    title: &str,
    action: SEL,
    target: id,
    key: &str,
    modifiers: u64,
    enabled: bool,
) -> id {
    let it = NSMenuItem::alloc(nil)
        .initWithTitle_action_keyEquivalent_(ns(title), action, ns(key))
        .autorelease();
    it.setTarget_(target);
    if modifiers != 0 {
        let _: () = msg_send![it, setKeyEquivalentModifierMask: modifiers];
    }
    if !enabled {
        let _: () = msg_send![it, setEnabled: NO];
    }
    menu.addItem_(it);
    it
}

/// Key-equivalent string for a function key (arrow keys are private-use chars).
fn arrow_key(code: u32) -> String {
    char::from_u32(code).map(String::from).unwrap_or_default()
}

/// Build the application menu. `target` is the Rust-backed controller object
/// (also the app delegate), so it stays alive for the whole process.
pub unsafe fn build(target: id) {
    let app = NSApp();
    let menubar = NSMenu::new(nil).autorelease();
    let app_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(app_item);
    app.setMainMenu_(menubar);

    // --- Application menu -------------------------------------------------
    let app_menu = NSMenu::new(nil).autorelease();
    app_menu.setAutoenablesItems(NO);
    item(
        app_menu,
        "About SyTube Desktop",
        selector("showAbout:"),
        target,
        "",
        0,
        true,
    );
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    app_menu.addItem_(sep);
    item(
        app_menu,
        "Settings…",
        selector("showSettings:"),
        target,
        ",",
        CMD,
        true,
    );
    // Requirement: update-from-GitHub-Release is a Coming Soon placeholder.
    item(
        app_menu,
        crate::updater::UpdateStatus::menu_title(),
        selector("checkForUpdates:"),
        target,
        "",
        0,
        false,
    );
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    app_menu.addItem_(sep);
    item(
        app_menu,
        "Hide SyTube Desktop",
        selector("hide:"),
        app,
        "h",
        CMD,
        true,
    );
    item(
        app_menu,
        "Hide Others",
        selector("hideOtherApplications:"),
        app,
        "h",
        CMD | OPTION,
        true,
    );
    item(
        app_menu,
        "Show All",
        selector("unhideAllApplications:"),
        app,
        "",
        0,
        true,
    );
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    app_menu.addItem_(sep);
    item(
        app_menu,
        "Quit SyTube Desktop",
        selector("terminate:"),
        app,
        "q",
        CMD,
        true,
    );
    app_item.setSubmenu_(app_menu);

    // --- File menu --------------------------------------------------------
    let file_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(file_item);
    let file_menu = NSMenu::new(nil).autorelease();
    item(
        file_menu,
        "New Window",
        selector("newWindow:"),
        target,
        "n",
        CMD,
        true,
    );
    item(
        file_menu,
        "Import Video…",
        selector("addVideo:"),
        target,
        "o",
        CMD,
        true,
    );
    item(
        file_menu,
        "Play",
        selector("playSelected:"),
        target,
        "\r",
        CMD,
        true,
    );
    item(
        file_menu,
        "Next Video",
        selector("nextVideo:"),
        target,
        &arrow_key(0xF703),
        CMD,
        true,
    );
    item(
        file_menu,
        "Previous Video",
        selector("previousVideo:"),
        target,
        &arrow_key(0xF702),
        CMD,
        true,
    );
    item(
        file_menu,
        "Close Window",
        selector("performClose:"),
        nil,
        "w",
        CMD,
        true,
    );
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    file_menu.addItem_(sep);
    item(
        file_menu,
        "Minimize",
        selector("performMiniaturize:"),
        nil,
        "m",
        CMD,
        true,
    );
    item(
        file_menu,
        "Zoom",
        selector("performZoom:"),
        nil,
        "",
        0,
        true,
    );
    file_item.setSubmenu_(file_menu);

    // --- View menu --------------------------------------------------------
    let view_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(view_item);
    let view_menu = NSMenu::new(nil).autorelease();
    for (i, name) in crate::settings::TABS.iter().enumerate() {
        let it = item(
            view_menu,
            name,
            selector("selectTab:"),
            target,
            &format!("{}", i + 1),
            CMD,
            true,
        );
        let _: () = msg_send![it, setTag: i as isize];
    }
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    view_menu.addItem_(sep);
    item(
        view_menu,
        "Toggle Dark Mode",
        selector("toggleTheme:"),
        target,
        "d",
        CMD | SHIFT,
        true,
    );
    item(
        view_menu,
        "Mini Player",
        selector("miniPlayer:"),
        target,
        "p",
        CMD | SHIFT,
        true,
    );
    item(
        view_menu,
        "Toggle Full Screen",
        selector("fullscreen:"),
        target,
        "f",
        CMD | OPTION,
        true,
    );
    item(
        view_menu,
        "Search Library…",
        selector("searchLibrary:"),
        target,
        "f",
        CMD,
        true,
    );
    view_item.setSubmenu_(view_menu);

    // --- Profile menu ------------------------------------------------------
    let profile_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(profile_item);
    let profile_menu = NSMenu::new(nil).autorelease();
    item(
        profile_menu,
        "Switch / Create Profile…",
        selector("switchProfile:"),
        target,
        "",
        0,
        true,
    );
    item(
        profile_menu,
        "Watch Later",
        selector("watchLater:"),
        target,
        "",
        0,
        true,
    );
    profile_item.setSubmenu_(profile_menu);

    // --- Window menu ------------------------------------------------------
    let window_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(window_item);
    let window_menu = NSMenu::new(nil).autorelease();
    item(
        window_menu,
        "Minimize",
        selector("performMiniaturize:"),
        nil,
        "m",
        CMD,
        true,
    );
    item(
        window_menu,
        "Zoom",
        selector("performZoom:"),
        nil,
        "",
        0,
        true,
    );
    let sep = NSMenuItem::separatorItem(nil).autorelease();
    window_menu.addItem_(sep);
    item(
        window_menu,
        "Bring All to Front",
        selector("arrangeInFront:"),
        nil,
        "",
        0,
        true,
    );
    window_item.setSubmenu_(window_menu);
    app.setWindowsMenu_(window_menu);

    // --- Help menu --------------------------------------------------------
    let help_item = NSMenuItem::new(nil).autorelease();
    menubar.addItem_(help_item);
    let help_menu = NSMenu::new(nil).autorelease();
    item(
        help_menu,
        "SyTube Desktop Help",
        selector("openGitHub:"),
        target,
        "",
        0,
        true,
    );
    item(
        help_menu,
        "GitHub Releases",
        selector("openReleases:"),
        target,
        "",
        0,
        true,
    );
    help_item.setSubmenu_(help_menu);
}

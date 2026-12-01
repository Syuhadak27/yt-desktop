//! SyTube Desktop — native macOS desktop shell.
//!
//! Entry point. All AppKit work happens on the main thread inside one
//! autorelease pool that stays alive for the whole event loop.

mod app;
mod library;
mod menu;
mod player;
mod settings;
mod updater;
mod util;
mod window;

use cocoa::appkit::{NSApp, NSApplication};
use cocoa::foundation::NSAutoreleasePool;

fn main() {
    unsafe {
        let _pool = NSAutoreleasePool::new(cocoa::base::nil);
        let app = NSApp();
        let controller = app::make_controller();
        app::install(controller);
        app.run();
    }
}

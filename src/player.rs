//! Local playback through AVFoundation (AVPlayer + AVPlayerLayer).
//!
//! Provides the desktop media features that do not need an online backend:
//! play/pause, seeking, 0.25x–2x speed, volume, fullscreen, mini player,
//! external subtitle files and chapter/subtitle read-out.

use crate::library::Subtitle;
use cocoa::appkit::{NSPoint, NSRect, NSSize, NSView};
use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::{NSAutoreleasePool, NSString};
use objc::{class, msg_send, sel, sel_impl, Encode, Encoding};

/// CoreMedia time value. `{CMTime=qiIq}` is the Objective-C type encoding.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct CMTime {
    pub value: i64,
    pub timescale: i32,
    pub flags: u32,
    pub epoch: i64,
}

unsafe impl Encode for CMTime {
    fn encode() -> Encoding {
        unsafe { Encoding::from_str("{CMTime=qiIq}") }
    }
}

impl CMTime {
    pub fn seconds(self) -> f64 {
        if self.timescale == 0 {
            0.0
        } else {
            self.value as f64 / self.timescale as f64
        }
    }
}

#[link(name = "CoreMedia", kind = "framework")]
extern "C" {
    fn CMTimeMakeWithSeconds(seconds: f64, preferred_timescale: i32) -> CMTime;
}

#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

pub struct Player {
    pub player: id,
    pub item: id,
    pub layer: id,
    pub container: id,
    pub subtitle_label: id,
}

impl Player {
    /// Attach a player layer and a subtitle overlay to a container view.
    pub unsafe fn new(container: id, frame: NSRect) -> Self {
        let player: id = msg_send![class!(AVPlayer), alloc];
        let player: id = msg_send![player, init];
        let player = player.autorelease();

        let layer: id = msg_send![class!(AVPlayerLayer), playerLayerWithPlayer: player];
        let _: () = msg_send![layer, setFrame: frame];
        let _: () = msg_send![layer, setVideoGravity: ns_string("AVLayerVideoGravityResizeAspect")];
        let _: () = msg_send![container, setWantsLayer: YES];
        let root: id = msg_send![container, layer];
        let _: () = msg_send![root, addSublayer: layer];

        // Subtitle overlay. Tag 51 lets the controller find it.
        let label: id = msg_send![class!(NSTextField), alloc];
        let label: id = msg_send![label, initWithFrame: NSRect::new(
            NSPoint::new(12.0, 8.0),
            NSSize::new(frame.size.width - 24.0, 34.0),
        )];
        let _: () = msg_send![label, setStringValue: ns_string("")];
        let _: () = msg_send![label, setEditable: NO];
        let _: () = msg_send![label, setSelectable: NO];
        let _: () = msg_send![label, setBezeled: NO];
        let _: () = msg_send![label, setDrawsBackground: NO];
        let font: id = msg_send![class!(NSFont), boldSystemFontOfSize: 15.0f64];
        let _: () = msg_send![label, setFont: font];
        let white: id = msg_send![class!(NSColor), whiteColor];
        let _: () = msg_send![label, setTextColor: white];
        let _: () = msg_send![label, setAlignment: 1usize]; // centered
        let _: () = msg_send![label, setTag: 51isize];
        let _: () = msg_send![label, setAutoresizingMask: 6u64]; // width + height
        container.addSubview_(label.autorelease());

        Self {
            player,
            item: nil,
            layer,
            container,
            subtitle_label: label,
        }
    }

    /// Move the video layer and subtitle overlay into another window's surface.
    pub unsafe fn attach_to(&mut self, container: id) {
        if container.is_null() || container == self.container {
            return;
        }
        let bounds: NSRect = msg_send![container, bounds];
        let _: () = msg_send![self.layer, setFrame: bounds];
        let _: () = msg_send![self.layer, removeFromSuperlayer];
        let root: id = msg_send![container, layer];
        let _: () = msg_send![root, addSublayer: self.layer];
        let _: () = msg_send![self.subtitle_label, removeFromSuperview];
        container.addSubview_(self.subtitle_label);
        self.container = container;
    }

    pub unsafe fn load(&mut self, path: &str) -> bool {
        let url: id = msg_send![class!(NSURL), fileURLWithPath: ns_string(path)];
        let item: id = msg_send![class!(AVPlayerItem), playerItemWithURL: url];
        if item.is_null() {
            return false;
        }
        if self.item.is_null() {
            let player: id = msg_send![class!(AVPlayer), playerWithPlayerItem: item];
            if player.is_null() {
                return false;
            }
            // Replace our placeholder player with a real one.
            let layer: id = msg_send![class!(AVPlayerLayer), playerLayerWithPlayer: player];
            let frame: NSRect = msg_send![self.layer, frame];
            let _: () = msg_send![layer, setFrame: frame];
            let root: id = msg_send![self.container, layer];
            let _: () = msg_send![self.layer, removeFromSuperlayer];
            let _: () = msg_send![root, addSublayer: layer];
            self.player = player;
            self.layer = layer;
        } else {
            let _: () = msg_send![self.player, replaceCurrentItemWithPlayerItem: item];
        }
        self.item = item;
        true
    }

    pub unsafe fn toggle(&self) {
        let rate: f32 = msg_send![self.player, rate];
        if rate > 0.0 {
            let _: () = msg_send![self.player, pause];
        } else {
            let _: () = msg_send![self.player, play];
        }
    }

    pub unsafe fn set_rate(&self, rate: f32) {
        let _: () = msg_send![self.player, setRate: rate];
    }

    pub unsafe fn set_volume(&self, volume: f32) {
        let _: () = msg_send![self.player, setVolume: volume];
    }

    pub unsafe fn seek(&self, seconds: f64) {
        let time = CMTimeMakeWithSeconds(seconds, 600);
        let _: () = msg_send![self.player, seekToTime: time];
    }

    pub unsafe fn time(&self) -> f64 {
        if self.player.is_null() {
            return 0.0;
        }
        let time: CMTime = msg_send![self.player, currentTime];
        time.seconds()
    }

    pub unsafe fn duration(&self) -> f64 {
        if self.item.is_null() {
            return 0.0;
        }
        let time: CMTime = msg_send![self.item, duration];
        time.seconds()
    }

    pub unsafe fn update_subtitle(&self, cues: &[Subtitle]) {
        let t = self.time();
        let current = cues.iter().find(|c| t >= c.start && t <= c.end);
        let text = current.map(|c| c.text.as_str()).unwrap_or("");
        let _: () = msg_send![self.subtitle_label, setStringValue: ns_string(text)];
    }
}

fn ns_string(s: &str) -> id {
    unsafe {
        let ns: id = msg_send![class!(NSString), alloc];
        let ns: id = msg_send![ns, initWithBytes: s.as_ptr() length: s.len() encoding: 4usize];
        ns.autorelease()
    }
}

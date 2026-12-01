//! Persistent, per-profile media library.
//!
//! The reference app stores its account data in the cloud. This desktop build
//! keeps an equivalent local model in
//! `~/Library/Application Support/SyTube Desktop/library.json`: profiles,
//! playlists, watch history, subscriptions, queue, offline copies, notes,
//! SponsorBlock segments, DeArrow titles, dislikes, captions and chapters.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn new_id(prefix: &str) -> String {
    format!("{}-{}-{}", prefix, now(), std::process::id())
}

pub fn support_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned());
    PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("SyTube Desktop")
}

fn library_file() -> PathBuf {
    support_dir().join("library.json")
}

pub fn media_dir() -> PathBuf {
    support_dir().join("Media")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub path: String,
    pub channel: String,
    pub added_at: u64,
    pub duration: f64,
    pub saved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Note {
    pub id: String,
    pub video: String,
    pub text: String,
    pub at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Chapter {
    pub title: String,
    pub start: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Subtitle {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileData {
    pub items: Vec<MediaItem>,
    pub history: Vec<String>,
    pub playlists: Vec<Playlist>,
    pub subscriptions: Vec<String>,
    pub queue: Vec<String>,
    pub watch_later: Vec<String>,
    pub notes: Vec<Note>,
    pub sponsor: HashMap<String, Vec<Segment>>,
    pub titles: HashMap<String, String>,
    pub dislikes: HashMap<String, u64>,
    pub captions: HashMap<String, Vec<Subtitle>>,
    pub chapters: HashMap<String, Vec<Chapter>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub profiles: Vec<Profile>,
    pub active: String,
    pub data: HashMap<String, ProfileData>,
}

impl Default for Library {
    fn default() -> Self {
        let profile = Profile {
            id: "default".to_owned(),
            name: "Default".to_owned(),
        };
        let mut data = HashMap::new();
        data.insert(profile.id.clone(), ProfileData::default());
        Self {
            profiles: vec![profile],
            active: "default".to_owned(),
            data,
        }
    }
}

impl Library {
    pub fn load() -> Self {
        let path = library_file();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = library_file();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn active_data(&self) -> &ProfileData {
        self.data
            .get(&self.active)
            .unwrap_or_else(|| self.data.values().next().unwrap())
    }

    pub fn active_data_mut(&mut self) -> &mut ProfileData {
        let key = self.active.clone();
        self.data.entry(key).or_default()
    }

    pub fn active_name(&self) -> String {
        self.profiles
            .iter()
            .find(|p| p.id == self.active)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Default".to_owned())
    }

    pub fn add_profile(&mut self, name: String) {
        let profile = Profile {
            id: new_id("profile"),
            name,
        };
        self.data.insert(profile.id.clone(), ProfileData::default());
        self.profiles.push(profile);
    }

    pub fn switch_profile(&mut self, id: &str) {
        if self.profiles.iter().any(|p| p.id == id) {
            self.active = id.to_owned();
        }
    }

    pub fn add_media(&mut self, path: &str) -> String {
        let file = Path::new(path);
        let title = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_owned();
        let channel = file
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Local files")
            .to_owned();
        let id = new_id("video");
        let item = MediaItem {
            id: id.clone(),
            title,
            path: path.to_owned(),
            channel,
            added_at: now(),
            duration: 0.0,
            saved: false,
        };
        self.active_data_mut().items.push(item);
        self.save();
        id
    }

    pub fn find(&self, id: &str) -> Option<&MediaItem> {
        self.active_data().items.iter().find(|i| i.id == id)
    }

    pub fn display_title(&self, item: &MediaItem) -> String {
        self.active_data()
            .titles
            .get(&item.id)
            .cloned()
            .unwrap_or_else(|| item.title.clone())
    }

    pub fn item_line(&self, item: &MediaItem) -> String {
        let title = self.display_title(item);
        let dislikes = self
            .active_data()
            .dislikes
            .get(&item.id)
            .map(|n| format!(" • {} dislikes", n))
            .unwrap_or_default();
        format!("{} — {}{}", title, item.channel, dislikes)
    }

    pub fn record_play(&mut self, id: &str) {
        let data = self.active_data_mut();
        data.history.retain(|v| v != id);
        data.history.insert(0, id.to_owned());
        data.history.truncate(200);
        self.save();
    }

    pub fn create_playlist(&mut self, name: String) -> String {
        let id = new_id("list");
        self.active_data_mut().playlists.push(Playlist {
            id: id.clone(),
            name,
            items: Vec::new(),
        });
        self.save();
        id
    }

    pub fn add_to_playlist(&mut self, playlist_id: &str, video_id: &str) {
        if let Some(list) = self
            .active_data_mut()
            .playlists
            .iter_mut()
            .find(|p| p.id == playlist_id)
        {
            if !list.items.iter().any(|v| v == video_id) {
                list.items.push(video_id.to_owned());
            }
        }
        self.save();
    }

    pub fn playlist_ids(&self, playlist_id: &str) -> Vec<String> {
        self.active_data()
            .playlists
            .iter()
            .find(|p| p.id == playlist_id)
            .map(|p| p.items.clone())
            .unwrap_or_default()
    }

    pub fn set_queue(&mut self, ids: Vec<String>, shuffle: bool) {
        let mut ids = ids;
        if shuffle {
            for i in (1..ids.len()).rev() {
                let j = (now() as usize + i * 7919) % (i + 1);
                ids.swap(i, j);
            }
        }
        self.active_data_mut().queue = ids;
        self.save();
    }

    pub fn toggle_watch_later(&mut self, id: &str) {
        let data = self.active_data_mut();
        if let Some(pos) = data.watch_later.iter().position(|v| v == id) {
            data.watch_later.remove(pos);
        } else {
            data.watch_later.insert(0, id.to_owned());
        }
        self.save();
    }

    pub fn toggle_subscription(&mut self, channel: &str) {
        let data = self.active_data_mut();
        if let Some(pos) = data.subscriptions.iter().position(|c| c == channel) {
            data.subscriptions.remove(pos);
        } else {
            data.subscriptions.push(channel.to_owned());
        }
        self.save();
    }

    pub fn add_note(&mut self, video: &str, text: String) {
        self.active_data_mut().notes.push(Note {
            id: new_id("note"),
            video: video.to_owned(),
            text,
            at: now(),
        });
        self.save();
    }

    pub fn toggle_offline(&mut self, id: &str) -> bool {
        let source = self.find(id).map(|i| i.path.clone());
        let Some(source) = source else { return false };
        let data = self.active_data_mut();
        let Some(item) = data.items.iter_mut().find(|i| i.id == id) else {
            return false;
        };
        if item.saved {
            let dest = media_dir().join(format!("{}.local", id));
            let _ = fs::remove_file(dest);
            item.saved = false;
        } else {
            let _ = fs::create_dir_all(media_dir());
            let dest = media_dir().join(format!("{}.local", id));
            if fs::copy(&source, &dest).is_ok() {
                item.saved = true;
                item.path = dest.to_string_lossy().into_owned();
            }
        }
        self.save();
        self.find(id).map(|i| i.saved).unwrap_or(false)
    }

    /// IDs shown by a tab: 0 Home, 1 Subscriptions, 2 History,
    /// 3 Playlists, 4 Watch later, 5 Search results.
    pub fn tab_ids(&self, tab: usize, query: &str) -> Vec<String> {
        let data = self.active_data();
        match tab {
            0 => {
                let mut items = data.items.clone();
                items.sort_by(|a, b| b.added_at.cmp(&a.added_at));
                items.into_iter().map(|i| i.id).collect()
            }
            1 => data
                .items
                .iter()
                .filter(|i| data.subscriptions.contains(&i.channel))
                .map(|i| i.id.clone())
                .collect(),
            2 => data.history.clone(),
            3 => data
                .playlists
                .iter()
                .flat_map(|p| p.items.iter().cloned())
                .collect(),
            4 => data.watch_later.clone(),
            _ => self.search(query),
        }
    }

    pub fn search(&self, query: &str) -> Vec<String> {
        let q = query.to_lowercase();
        self.active_data()
            .items
            .iter()
            .filter(|i| {
                self.display_title(i).to_lowercase().contains(&q)
                    || i.channel.to_lowercase().contains(&q)
            })
            .map(|i| i.id.clone())
            .collect()
    }

    /// Parse a sibling `.srt` file or an explicit path into subtitles.
    pub fn load_srt(&mut self, id: &str, path: Option<&str>) {
        let srt_path = path.map(PathBuf::from).unwrap_or_else(|| {
            let item_path = self.find(id).map(|i| i.path.clone()).unwrap_or_default();
            Path::new(&item_path).with_extension("srt")
        });
        let Ok(text) = fs::read_to_string(srt_path) else {
            return;
        };
        let mut cues = Vec::new();
        let mut index = 0;
        let blocks: Vec<&str> = text.trim().split("\n\n").collect();
        for block in blocks {
            let mut lines = block.lines();
            let _ = lines.next(); // sequence number
            if let Some(timing) = lines.next() {
                if let Some((start, end)) = timing.split_once(" --> ") {
                    if let (Some(a), Some(b)) = (parse_srt_time(start), parse_srt_time(end)) {
                        cues.push(Subtitle {
                            start: a,
                            end: b,
                            text: lines.collect::<Vec<_>>().join("\n"),
                        });
                    }
                }
            }
            index += 1;
            let _ = index;
        }
        self.active_data_mut().captions.insert(id.to_owned(), cues);
        self.save();
    }
}

fn parse_srt_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let sec: f64 = parts[2].parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

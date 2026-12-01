//! GitHub Releases updater — **coming soon**.
//!
//! The reference Android app ships `AppUpdateChecker2` (REA evidence
//! `ev_5f99c9f9…`): a version-JSON fetch task, a parsed update manifest, an
//! APK downloader with progress/stall handling, release notes and a settings
//! switch. This module is the macOS counterpart's placeholder. It is exposed
//! in the app menu and Preferences but deliberately performs **no** network
//! access and does not download or install anything.
//!
//! Planned shape for a future release:
//!   1. GET `https://api.github.com/repos/<owner>/<repo>/releases/latest`
//!      with a `User-Agent` header, with a cached "last checked" timestamp.
//!   2. Compare semver against `env!("CARGO_PKG_VERSION")`.
//!   3. Show a native panel with release notes and an "Open in browser"
//!      button linking to the GitHub release page (no auto-install on macOS;
//!      a signed/notarized Sparkle-style flow would be a separate project).
//!   4. Respect a "check automatically" preference, at most once per day.

/// Public status of the update feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStatus {
    ComingSoon,
}

impl UpdateStatus {
    pub fn label(self) -> &'static str {
        match self {
            UpdateStatus::ComingSoon => "Coming soon",
        }
    }

    pub fn menu_title() -> &'static str {
        "Check for Updates… (Coming Soon)"
    }

    pub fn explanation() -> &'static str {
        "Updates from GitHub Releases are not wired up in this build yet. \
         When released, the app will check the latest release, show its notes \
         and let you open the download in your browser."
    }
}

/// Landing page used by the Help menu and the future updater panel.
pub const RELEASES_URL: &str = "https://github.com/Syuhadak27/SyTube/releases";

/// Query the current feature state. No I/O, by design.
pub fn status() -> UpdateStatus {
    UpdateStatus::ComingSoon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updater_is_explicitly_coming_soon() {
        assert_eq!(status(), UpdateStatus::ComingSoon);
        assert_eq!(status().label(), "Coming soon");
    }
}

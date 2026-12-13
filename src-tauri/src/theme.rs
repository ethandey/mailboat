//! Settings → Appearance → Theme. Setting it on the app (not in CSS) means
//! macOS draws the window's glass in that look, and the web view's
//! `prefers-color-scheme` follows, so the page's styles and the dark
//! styles emails bring all agree.
//!
//! On Linux the web view follows GTK's "prefer dark" setting. tao 0.38
//! (Tauri's window layer since Tauri 2.13) follows the desktop for "follow
//! the system" (`None`), reading the freedesktop settings portal, but when
//! the desktop's theme changes it applies that even over a theme chosen in
//! Settings. So on Linux a chosen light or dark is put back whenever
//! something changes GTK's setting under it (`linux::watch`). Every theme
//! goes through tao, as on the other systems: its requests and the
//! desktop's changes share one queue, so they're applied in order.

use mail_core::settings::Theme;
use tauri::AppHandle;

pub fn apply(app: &AppHandle, theme: Theme) {
    // On Linux a theme already applied isn't applied again: for "System"
    // tao reads the desktop's on the main thread, and a stalled portal
    // would hold the window up on every settings save.
    #[cfg(target_os = "linux")]
    if !linux::choose(theme) {
        return;
    }
    app.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}

#[cfg(target_os = "linux")]
pub mod linux {
    use std::sync::atomic::{AtomicU8, Ordering};

    use mail_core::settings::Theme;

    /// The theme chosen in Settings: 0 system, 1 light, 2 dark; `UNSET`
    /// before the first is applied.
    static CHOICE: AtomicU8 = AtomicU8::new(UNSET);
    const UNSET: u8 = u8::MAX;

    /// Records a choice before it's applied, so `watch` sees it, never the
    /// one before. False when it was already the choice.
    pub(super) fn choose(theme: Theme) -> bool {
        let chosen = code(theme);
        CHOICE.swap(chosen, Ordering::AcqRel) != chosen
    }

    fn code(theme: Theme) -> u8 {
        match theme {
            Theme::System => 0,
            Theme::Light => 1,
            Theme::Dark => 2,
        }
    }

    /// Whether GTK should prefer dark for a chosen theme: None for "follow
    /// the system", which tao keeps up with the desktop by itself.
    pub fn held(code: u8) -> Option<bool> {
        match code {
            1 => Some(false),
            2 => Some(true),
            _ => None,
        }
    }

    /// Puts a chosen theme back whenever GTK's "prefer dark" changes under
    /// it. GTK tells after the change, on the main thread, whoever made it
    /// (tao, when the desktop's theme changes), so this always comes last.
    /// Setting the value it already has tells again, and then stops. Call
    /// once, on the main thread, after GTK has started (in `setup`).
    pub fn watch() {
        use gtk::prelude::GtkSettingsExt;
        let Some(settings) = gtk::Settings::default() else {
            return;
        };
        settings.connect_gtk_application_prefer_dark_theme_notify(|settings| {
            if let Some(dark) = held(CHOICE.load(Ordering::Acquire)) {
                if settings.is_gtk_application_prefer_dark_theme() != dark {
                    settings.set_gtk_application_prefer_dark_theme(dark);
                }
            }
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_chosen_theme_is_held_and_the_system_one_is_left_to_the_desktop() {
            assert_eq!(held(code(Theme::System)), None);
            assert_eq!(held(code(Theme::Light)), Some(false));
            assert_eq!(held(code(Theme::Dark)), Some(true));
            assert_eq!(held(UNSET), None);
        }

        #[test]
        fn a_theme_already_chosen_is_not_applied_again() {
            choose(Theme::Dark);
            assert!(!choose(Theme::Dark));
            assert!(choose(Theme::System));
            assert!(!choose(Theme::System));
            assert!(choose(Theme::Light));
        }
    }
}

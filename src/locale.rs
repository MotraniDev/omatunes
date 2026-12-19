use std::sync::atomic::{AtomicU8, Ordering};

const LANG_EN: u8 = 0;
const LANG_AR: u8 = 1;

static CURRENT_LANG: AtomicU8 = AtomicU8::new(LANG_EN);

pub struct Strings {
    pub is_arabic:        bool,
    pub sidebar_folders:  &'static str,
    pub no_track:         &'static str,
    pub no_tracks_found:  &'static str,
    pub select_folder:    &'static str,
    pub unknown:          &'static str,
    track_singular:       &'static str,
    track_plural:         &'static str,

    // Navigation & main UI
    pub artists:          &'static str,
    pub albums:           &'static str,
    pub genres:           &'static str,
    pub playlists:        &'static str,
    pub autoplaylists:    &'static str,
    pub smart_playlists:  &'static str,
    pub queue:            &'static str,
    pub clear:            &'static str,
    pub visualizer:       &'static str,
    pub lyrics:           &'static str,
    pub search_placeholder: &'static str,
    pub add_to_playlist:  &'static str,
    pub col_title:        &'static str,
    pub col_artist:       &'static str,
    pub col_album:        &'static str,
    pub col_genre:        &'static str,
    pub col_year:         &'static str,
    pub col_duration:     &'static str,
    pub col_plays:        &'static str,
    pub col_liked:        &'static str,
    pub all_artists:      &'static str,
    pub create_playlist:  &'static str,
    pub search_artists:   &'static str,
    pub search_albums:    &'static str,
    pub search_genres:    &'static str,

    // Settings dialog
    pub app_settings:     &'static str,
    pub tab_library:      &'static str,
    pub tab_playback:     &'static str,
    pub tab_display:      &'static str,
    pub tab_fonts:        &'static str,
    pub tab_theme:        &'static str,
    pub tab_visualizer:   &'static str,
    pub tab_shortcuts:    &'static str,
    pub display_header:   &'static str,
    pub ui_scale:         &'static str,
    pub language_label:   &'static str,
    pub language_auto:    &'static str,
    pub language_en:      &'static str,
    pub language_ar:      &'static str,
    pub direction_label:  &'static str,
    pub direction_auto:   &'static str,
    pub direction_ltr:    &'static str,
    pub direction_rtl:    &'static str,
    pub achievements_vis: &'static str,
    pub achievements_cb:  &'static str,
    pub toasts_label:     &'static str,
    pub toasts_cb:        &'static str,
    pub save:             &'static str,
    pub cancel:           &'static str,
    pub browse:           &'static str,
}

impl Strings {
    pub fn track_count(&self, n: usize) -> String {
        if n == 1 {
            format!("1 {}", self.track_singular)
        } else {
            format!("{} {}", n, self.track_plural)
        }
    }
}

static EN: Strings = Strings {
    is_arabic:        false,
    sidebar_folders:  "Folders",
    no_track:         "No track",
    no_tracks_found:  "No tracks found",
    select_folder:    "Select a folder",
    unknown:          "Unknown",
    track_singular:   "track",
    track_plural:     "tracks",

    artists:          "Artists",
    albums:           "Albums",
    genres:           "Genres",
    playlists:        "Playlists",
    autoplaylists:    "Auto",
    smart_playlists:  "Smart",
    queue:            "Queue",
    clear:            "Clear",
    visualizer:       "Visualizer",
    lyrics:           "Lyrics",
    search_placeholder: "Search...",
    add_to_playlist:  "Add to Playlist",
    col_title:        "Title",
    col_artist:       "Artist",
    col_album:        "Album",
    col_genre:        "Genre",
    col_year:         "Year",
    col_duration:     "Duration",
    col_plays:        "Plays",
    col_liked:        "Liked",
    all_artists:      "All Artists",
    create_playlist:  "Create Playlist",
    search_artists:   "Search Artists...",
    search_albums:    "Search Albums...",
    search_genres:    "Search Genres...",

    app_settings:     "App Settings",
    tab_library:      "Library",
    tab_playback:     "Playback",
    tab_display:      "Display",
    tab_fonts:        "Fonts",
    tab_theme:        "Theme",
    tab_visualizer:   "Visualizer",
    tab_shortcuts:    "Shortcuts",
    display_header:   "Display & Appearance",
    ui_scale:         "UI Scale (Zoom)",
    language_label:   "Language",
    language_auto:    "Auto (System)",
    language_en:      "English",
    language_ar:      "العربية (Arabic)",
    direction_label:  "UI Direction",
    direction_auto:   "Auto (follow language)",
    direction_ltr:    "Left-to-Right (LTR)",
    direction_rtl:    "Right-to-Left (RTL)",
    achievements_vis: "Achievements UI Visibility",
    achievements_cb:  "Show achievements icons in the main UI",
    toasts_label:     "Toast Notifications",
    toasts_cb:        "Show toast notifications",
    save:             "Save",
    cancel:           "Cancel",
    browse:           "Browse",
};

static AR: Strings = Strings {
    is_arabic:        true,
    sidebar_folders:  "المجلدات",
    no_track:         "لا يوجد مقطع",
    no_tracks_found:  "لم يتم العثور على مقاطع",
    select_folder:    "اختر مجلداً",
    unknown:          "غير معروف",
    track_singular:   "مقطع",
    track_plural:     "مقاطع",

    artists:          "الفنانون",
    albums:           "الألبومات",
    genres:           "الأنواع",
    playlists:        "قوائم التشغيل",
    autoplaylists:    "تلقائية",
    smart_playlists:  "ذكية",
    queue:            "قائمة الانتظار",
    clear:            "مسح",
    visualizer:       "المرئيات",
    lyrics:           "كلمات الأغنية",
    search_placeholder: "بحث...",
    add_to_playlist:  "إضافة إلى قائمة تشغيل",
    col_title:        "العنوان",
    col_artist:       "الفنان",
    col_album:        "الألبوم",
    col_genre:        "النوع",
    col_year:         "السنة",
    col_duration:     "المدة",
    col_plays:        "التشغيلات",
    col_liked:        "المفضلة",
    all_artists:      "كل الفنانين",
    create_playlist:  "إنشاء قائمة تشغيل",
    search_artists:   "بحث في الفنانين...",
    search_albums:    "بحث في الألبومات...",
    search_genres:    "بحث في الأنواع...",

    app_settings:     "إعدادات التطبيق",
    tab_library:      "المكتبة",
    tab_playback:     "التشغيل",
    tab_display:      "العرض",
    tab_fonts:        "الخطوط",
    tab_theme:        "السمة",
    tab_visualizer:   "المرئيات",
    tab_shortcuts:    "الاختصارات",
    display_header:   "العرض والمظهر",
    ui_scale:         "حجم الواجهة",
    language_label:   "اللغة",
    language_auto:    "تلقائي (النظام)",
    language_en:      "English",
    language_ar:      "العربية (Arabic)",
    direction_label:  "اتجاه الواجهة",
    direction_auto:   "تلقائي (حسب اللغة)",
    direction_ltr:    "من اليسار إلى اليمين (LTR)",
    direction_rtl:    "من اليمين إلى اليسار (RTL)",
    achievements_vis: "إظهار الإنجازات في الواجهة",
    achievements_cb:  "إظهار أيقونات الإنجازات في الواجهة الرئيسية",
    toasts_label:     "الإشعارات المنبثقة",
    toasts_cb:        "إظهار الإشعارات المنبثقة",
    save:             "حفظ",
    cancel:           "إلغاء",
    browse:           "تصفح",
};

/// Resolves `"auto"` to the system locale from `$LC_ALL` / `$LANG`.
pub fn effective_language(setting: &str) -> &'static str {
    let trimmed = setting.trim().to_ascii_lowercase();
    if trimmed == "ar" || trimmed.starts_with("ar_") || trimmed.starts_with("ar-") {
        return "ar";
    }
    if trimmed == "en" || trimmed.starts_with("en_") || trimmed.starts_with("en-") {
        return "en";
    }
    // Auto-detect from environment
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            let v = val.trim().to_ascii_lowercase();
            if v.starts_with("ar") {
                return "ar";
            }
            if !v.is_empty() && v != "c" && v != "posix" {
                return "en";
            }
        }
    }
    "en"
}

pub fn is_rtl_language(setting: &str) -> bool {
    effective_language(setting) == "ar"
}

pub fn for_language(setting: &str) -> &'static Strings {
    match effective_language(setting) {
        "ar" => &AR,
        _ => &EN,
    }
}

pub fn set_language(setting: &str) -> &'static Strings {
    let code = match effective_language(setting) {
        "ar" => LANG_AR,
        _ => LANG_EN,
    };
    CURRENT_LANG.store(code, Ordering::Relaxed);
    get()
}

pub fn load() {
    let lang = crate::config::get().language;
    let _ = set_language(&lang);
}

pub fn get() -> &'static Strings {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        LANG_AR => &AR,
        _ => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_resolution_and_strings() {
        assert_eq!(effective_language("ar"), "ar");
        assert_eq!(effective_language("ar_DZ.UTF-8"), "ar");
        assert_eq!(effective_language("en"), "en");
        assert!(is_rtl_language("ar"));
        assert!(!is_rtl_language("en"));
        assert!(for_language("ar").is_arabic);
        assert!(!for_language("en").is_arabic);
    }
}

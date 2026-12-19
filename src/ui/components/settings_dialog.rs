use std::sync::OnceLock;

use iced::widget::{button, checkbox, column, container, pick_list, radio, row, scrollable, slider, text, text_input, Space};
use iced::{Alignment, Element, Length};

use crate::app::{Message, SettingsState, SettingsTab};
use crate::font_index::{FontInfo, ScriptClass};
use crate::ui::rtl::{align_start, bidi_text, padding_se, row_dir, shaping_for};
use crate::ui::theme;
use crate::ui::icons::{ICON_LIBRARY, ICON_SLIDERS, ICON_MONITOR, ICON_FONT, ICON_PALETTE, ICON_KEYBOARD, ICON_FOLDER, ICON_AUTO_SCAN, ICON_VOLUME_HIGH, ICON_CHECK, ICON_TIMES, ICON_SORT_UP, ICON_SORT_DOWN, NERD_FONT_MONO, ui_font, ui_font_bold, ui_font_for, ui_font_for_bold};

fn tab_button<'a>(
    icon: &'static str,
    label: &'static str,
    tab: SettingsTab,
    is_selected: bool,
    is_rtl: bool,
) -> Element<'a, Message> {
    let items: Vec<Element<'a, Message>> = vec![
        text(icon).font(NERD_FONT_MONO).size(16).color(
            if is_selected { theme::accent() } else { theme::overlay0() }
        ).into(),
        Space::with_width(8).into(),
        text(bidi_text(label)).font(ui_font_for_bold(label)).shaping(shaping_for(label)).size(14).color(
            if is_selected { theme::text() } else { theme::subtext() }
        ).into(),
        Space::with_width(Length::Fill).into(),
    ];
    button(
        row_dir(items, is_rtl)
            .width(Length::Fill)
            .align_y(Alignment::Center)
    )
    .on_press(Message::SettingsTabChanged(tab))
    .padding([10, 12])
    .width(Length::Fill)
    .style(move |_t: &iced::Theme, status: iced::widget::button::Status| {
        let hovered = status == iced::widget::button::Status::Hovered
            || status == iced::widget::button::Status::Pressed;
        iced::widget::button::Style {
            background: if is_selected || hovered {
                Some(iced::Background::Color(theme::surface0()))
            } else {
                None
            },
            text_color: if is_selected { theme::text() } else { theme::subtext() },
            border: iced::Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    })
    .into()
}

fn field_label(label: &'static str) -> Element<'static, Message> {
    text(bidi_text(label)).size(12).font(ui_font_for_bold(label)).shaping(shaping_for(label)).color(theme::subtext()).into()
}

fn section_header(label: &'static str) -> Element<'static, Message> {
    text(bidi_text(label)).size(15).font(ui_font_for_bold(label)).shaping(shaping_for(label)).color(theme::accent()).into()
}

fn script_badge<'a>(class: ScriptClass) -> Element<'a, Message> {
    let label = match class {
        ScriptClass::Latin => "Latin",
        ScriptClass::Cjk => "CJK",
        ScriptClass::Hangul => "Korean",
        ScriptClass::Arabic => "Arabic",
        ScriptClass::Cyrillic => "Cyrillic",
        ScriptClass::Greek => "Greek",
        ScriptClass::Hebrew => "Hebrew",
        ScriptClass::Devanagari => "Devanagari",
        ScriptClass::Thai => "Thai",
        ScriptClass::Emoji => "Emoji",
        ScriptClass::NerdSymbols => "Symbols",
    };
    container(
        text(label)
            .size(9)
            .font(ui_font_bold())
            .color(theme::accent())
    )
    .padding([2, 5])
    .style(|_| iced::widget::container::Style {
        background: Some(iced::Background::Color(theme::with_alpha(theme::accent(), 0.12))),
        border: iced::Border {
            radius: 3.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

/// All installed font families, probed exactly once per process.
///
/// `font_index::fonts()` costs ~29 ms on first call (a cmap probe per family)
/// and is a `OnceLock` internally, but we cache the `&'static` result here so
/// the settings dialog never re-probes and never pays for it on a hot path.
/// The single probe happens the first time the settings dialog is opened.
fn installed_fonts() -> &'static Vec<FontInfo> {
    static CACHE: OnceLock<&'static Vec<FontInfo>> = OnceLock::new();
    *CACHE.get_or_init(|| crate::font_index::fonts())
}

/// Fallback font list used only when the system scan finds nothing. Built
/// lazily and cached; these families carry no coverage data (empty `classes`),
/// so the browser shows them without sample glyphs.
fn fallback_fonts() -> &'static Vec<FontInfo> {
    static CACHE: OnceLock<Vec<FontInfo>> = OnceLock::new();
    CACHE.get_or_init(|| {
        crate::ui::icons::AVAILABLE_FONT_FAMILIES
            .iter()
            .map(|f| FontInfo {
                family: f.to_string(),
                classes: Vec::new(),
                path: std::path::PathBuf::new(),
            })
            .collect()
    })
}

/// Every script class in a stable order, for the coverage legend.
const ALL_SCRIPT_CLASSES: &[ScriptClass] = &[
    ScriptClass::Latin,
    ScriptClass::Cjk,
    ScriptClass::Hangul,
    ScriptClass::Arabic,
    ScriptClass::Cyrillic,
    ScriptClass::Greek,
    ScriptClass::Hebrew,
    ScriptClass::Devanagari,
    ScriptClass::Thai,
    ScriptClass::Emoji,
    ScriptClass::NerdSymbols,
];

/// Build an `iced::Font` for a family name, interning the name so
/// `Family::Name`'s `'static` bound is satisfied. The leak is bounded by the
/// number of installed families (~295) and memoized by `intern_family`.
fn font_for_family(family: &str) -> iced::Font {
    iced::Font {
        family: iced::font::Family::Name(crate::ui::icons::intern_family(family)),
        weight: iced::font::Weight::Normal,
        stretch: iced::font::Stretch::Normal,
        style: iced::font::Style::Normal,
    }
}

/// A small square icon button matching the dialog's secondary-button look.
fn icon_button(icon: &'static str, message: Message) -> Element<'static, Message> {
    button(text(icon).font(NERD_FONT_MONO).size(12).color(theme::overlay0()))
        .on_press(message)
        .padding([2, 6])
        .style(theme::secondary_button)
        .into()
}

pub fn view<'a>(state: &'a SettingsState, is_rtl: bool) -> Element<'a, Message> {
    let s = crate::locale::for_language(&state.language);
    let preview_rtl = crate::config::resolve_is_rtl(&state.ui_direction, &state.language);
    // Use the active saved direction for layout so switching previews without jarring jump until Save,
    // while translated strings preview immediately inside the dialog.
    let dir = is_rtl;
    let _ = preview_rtl;

    // ── Shared data ───────────────────────────────────────────────────────────
    let theme_sources = vec![
        "System".to_string(),
        "Preset".to_string(),
        "Custom".to_string(),
    ];

    let presets = vec![
        "Nord".to_string(),
        "Catppuccin Mocha".to_string(),
        "Catppuccin Latte".to_string(),
        "Dracula".to_string(),
        "Gruvbox (Dark)".to_string(),
        "Everforest (Dark)".to_string(),
        "Monokai".to_string(),
    ];

    let playback_contexts: Vec<(&str, &str, &str)> = vec![
        ("album", "Album", "\u{f001}"),
        ("artist", "Artist", "\u{f4ff}"),
        ("genre", "Genre", "\u{f02b}"),
        ("user_playlist", "User Playlist", "\u{f0cb8}"),
        ("smart_playlist", "Smart Playlist", "\u{f0d25}"),
    ];

    // ── Nav sidebar ───────────────────────────────────────────────────────────
    let nav = column![
        tab_button(ICON_LIBRARY, s.tab_library, SettingsTab::Library, state.selected_tab == SettingsTab::Library, dir),
        tab_button(ICON_SLIDERS, s.tab_playback, SettingsTab::Playback, state.selected_tab == SettingsTab::Playback, dir),
        tab_button(ICON_MONITOR, s.tab_display, SettingsTab::Display, state.selected_tab == SettingsTab::Display, dir),
        tab_button(ICON_FONT, s.tab_fonts, SettingsTab::Fonts, state.selected_tab == SettingsTab::Fonts, dir),
        tab_button(ICON_PALETTE, s.tab_theme, SettingsTab::Theme, state.selected_tab == SettingsTab::Theme, dir),
        tab_button(crate::ui::icons::ICON_VISUALIZER, s.tab_visualizer, SettingsTab::Visualizer, state.selected_tab == SettingsTab::Visualizer, dir),
        tab_button(ICON_KEYBOARD, s.tab_shortcuts, SettingsTab::Shortcuts, state.selected_tab == SettingsTab::Shortcuts, dir),
    ]
    .spacing(4)
    .width(160)
    .padding(padding_se(0.0, 12.0, 0.0, 0.0, dir));

    // ── Right panel content ───────────────────────────────────────────────────
    let content: Element<'a, Message> = match state.selected_tab {
        SettingsTab::Library => {
            let music_input = text_input("e.g. ~/Music", &state.music_dir)
                .on_input(Message::SettingsMusicDirChanged)
                .padding(8);

            let browse_btn = button(text("Browse").color(theme::text()))
                .on_press(Message::PickMusicFolder)
                .padding([8, 14])
                .style(theme::secondary_button);

            let interval_input = text_input("e.g. 15", &state.auto_scan.interval_minutes.to_string())
                .on_input(Message::SettingsAutoScanIntervalChanged)
                .padding(8);

            let mut panel = column![
                section_header("Library"),
                Space::with_height(16),
                row![
                    text(ICON_FOLDER).font(NERD_FONT_MONO).size(14).color(theme::overlay0()),
                    Space::with_width(6),
                    field_label("Music Library Path"),
                ].align_y(Alignment::Center),
                Space::with_height(6),
                row![
                    music_input.width(Length::Fill),
                    Space::with_width(8),
                    browse_btn,
                ].align_y(Alignment::Center),
                Space::with_height(16),
                row![
                    text(ICON_AUTO_SCAN).font(NERD_FONT_MONO).size(14).color(theme::overlay0()),
                    Space::with_width(6),
                    field_label("Library Scan Mode"),
                ].align_y(Alignment::Center),
                Space::with_height(8),
                column![
                    radio("Manual (F5 to scan)", "manual", Some(state.auto_scan.mode.as_str()), |_| Message::SettingsAutoScanModeChanged("manual".to_string()))
                        .spacing(8),
                    radio("On Startup", "startup", Some(state.auto_scan.mode.as_str()), |_| Message::SettingsAutoScanModeChanged("startup".to_string()))
                        .spacing(8),
                    radio("Periodic", "periodic", Some(state.auto_scan.mode.as_str()), |_| Message::SettingsAutoScanModeChanged("periodic".to_string()))
                        .spacing(8),
                ].spacing(4),
            ].spacing(0);

            if state.auto_scan.mode == "periodic" {
                panel = panel.push(Space::with_height(12));
                panel = panel.push(field_label("Scan Interval (minutes)"));
                panel = panel.push(Space::with_height(6));
                panel = panel.push(interval_input);
            }

            panel = panel.push(Space::with_height(16));
            panel = panel.push(
                button(
                    row![
                        text(ICON_AUTO_SCAN).font(NERD_FONT_MONO).size(14),
                        Space::with_width(8),
                        text("Rescan Library Now (F5)").size(13).font(ui_font_bold()),
                    ].align_y(Alignment::Center)
                )
                .on_press(Message::RescanLibrary)
                .style(theme::secondary_button)
                .padding([8, 16])
            );

            scrollable(column![panel].width(Length::Fill).spacing(0).padding(padding_se(0.0, 8.0, 0.0, 0.0, dir)))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }

        SettingsTab::Playback => {
            let vol_slider = slider(0.0..=1.0f32, state.initial_volume, Message::SettingsInitialVolumeChanged)
                .step(0.01_f32);
            let vol_label = text(format!("{:.0}%", state.initial_volume * 100.0))
                .size(12)
                .color(theme::text());

            let mut defaults_table = column![
                Space::with_height(8),
                row![
                    text("Context").font(ui_font_bold()).size(12).color(theme::subtext()).width(Length::FillPortion(3)),
                    text("Shuffle").font(ui_font_bold()).size(12).color(theme::subtext()).width(Length::FillPortion(1)),
                    text("Repeat").font(ui_font_bold()).size(12).color(theme::subtext()).width(Length::FillPortion(1)),
                ]
                .align_y(Alignment::Center)
                .spacing(8),
            ]
            .spacing(0);

            let toggle_btn = |enabled: bool, on_press: Message| -> Element<'a, Message> {
                button(
                    text(if enabled { ICON_CHECK } else { ICON_TIMES })
                        .font(NERD_FONT_MONO)
                        .size(14)
                        .color(if enabled { theme::accent() } else { theme::overlay0() })
                )
                .on_press(on_press)
                .padding([4, 8])
                .style(move |_t: &iced::Theme, status: iced::widget::button::Status| {
                    let hovered = status == iced::widget::button::Status::Hovered
                        || status == iced::widget::button::Status::Pressed;
                    iced::widget::button::Style {
                        background: if hovered {
                            Some(iced::Background::Color(theme::surface0()))
                        } else {
                            None
                        },
                        text_color: if enabled { theme::accent() } else { theme::overlay0() },
                        border: iced::Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })
                .into()
            };

            for (key, label, icon) in &playback_contexts {
                let entry = match *key {
                    "album" => &state.playback_defaults.album,
                    "artist" => &state.playback_defaults.artist,
                    "genre" => &state.playback_defaults.genre,
                    "user_playlist" => &state.playback_defaults.user_playlist,
                    "smart_playlist" => &state.playback_defaults.smart_playlist,
                    _ => unreachable!(),
                };
                defaults_table = defaults_table.push(
                    row![
                        row![
                            text(*icon).font(NERD_FONT_MONO).size(12).color(theme::overlay0()),
                            Space::with_width(6),
                            text(*label).font(ui_font()).size(13).color(theme::text()),
                        ]
                        .align_y(Alignment::Center)
                        .width(Length::FillPortion(3)),
                        container(toggle_btn(
                            entry.shuffle,
                            Message::SettingsPlaybackDefaultChanged(key.to_string(), "shuffle".to_string(), !entry.shuffle),
                        ))
                        .width(Length::FillPortion(1))
                        .center_x(Length::Fill),
                        container(toggle_btn(
                            entry.repeat,
                            Message::SettingsPlaybackDefaultChanged(key.to_string(), "repeat".to_string(), !entry.repeat),
                        ))
                        .width(Length::FillPortion(1))
                        .center_x(Length::Fill),
                    ]
                    .align_y(Alignment::Center)
                    .spacing(8),
                );
            }

            scrollable(
                column![
                    section_header("Playback"),
                    Space::with_height(16),
                    row![
                        text(ICON_VOLUME_HIGH).font(NERD_FONT_MONO).size(14).color(theme::overlay0()),
                        Space::with_width(6),
                        field_label("Initial Volume"),
                    ].align_y(Alignment::Center),
                    Space::with_height(6),
                    row![vol_slider, Space::with_width(12), vol_label].align_y(Alignment::Center),
                    Space::with_height(16),
                    section_header("Per-Context Defaults"),
                    Space::with_height(6),
                    text("When you start playback from each context, these default shuffle/repeat states apply.")
                        .size(11)
                        .color(theme::overlay0()),
                    defaults_table,
                ]
                .width(Length::Fill)
                .spacing(0)
                .padding(padding_se(0.0, 8.0, 0.0, 0.0, dir)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }

        SettingsTab::Display => {
            let scale_slider = slider(0.5..=2.5f32, state.font_scale, Message::SettingsFontScaleChanged)
                .step(0.05_f32);
            let scale_label = text(format!("{:.2}x", state.font_scale)).size(12).color(theme::text());

            let lang_selected = match state.language.trim().to_ascii_lowercase().as_str() {
                "ar" => "ar",
                "en" => "en",
                _ => "auto",
            };
            let dir_selected = match state.ui_direction.trim().to_ascii_lowercase().as_str() {
                "rtl" => "rtl",
                "ltr" => "ltr",
                _ => "auto",
            };
            let resolved_dir_badge = if crate::config::resolve_is_rtl(&state.ui_direction, &state.language) {
                "RTL"
            } else {
                "LTR"
            };

            let card_style = |_: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(theme::lerp_color(theme::mantle(), theme::surface0(), 0.35))),
                border: iced::Border {
                    color: theme::surface0(),
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..Default::default()
            };

            let dir_pill = container(
                text(resolved_dir_badge)
                    .size(10)
                    .font(ui_font_bold())
                    .color(theme::base()),
            )
            .padding([2, 6])
            .style(|_| iced::widget::container::Style {
                background: Some(iced::Background::Color(theme::accent())),
                border: iced::Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

            let lang_group = container(
                column![
                    radio(bidi_text(s.language_auto), "auto", Some(lang_selected), |_| Message::SettingsLanguageChanged("auto".to_string()))
                        .font(ui_font_for(s.language_auto))
                        .text_shaping(shaping_for(s.language_auto))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                    radio(bidi_text(s.language_en), "en", Some(lang_selected), |_| Message::SettingsLanguageChanged("en".to_string()))
                        .font(ui_font_for(s.language_en))
                        .text_shaping(shaping_for(s.language_en))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                    radio(bidi_text(s.language_ar), "ar", Some(lang_selected), |_| Message::SettingsLanguageChanged("ar".to_string()))
                        .font(ui_font_for(s.language_ar))
                        .text_shaping(shaping_for(s.language_ar))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                ]
                .spacing(6)
                .align_x(Alignment::Start),
            )
            .width(Length::Fill)
            .padding([8, 14])
            .style(card_style);

            let dir_group = container(
                column![
                    radio(bidi_text(s.direction_auto), "auto", Some(dir_selected), |_| Message::SettingsUiDirectionChanged("auto".to_string()))
                        .font(ui_font_for(s.direction_auto))
                        .text_shaping(shaping_for(s.direction_auto))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                    radio(bidi_text(s.direction_ltr), "ltr", Some(dir_selected), |_| Message::SettingsUiDirectionChanged("ltr".to_string()))
                        .font(ui_font_for(s.direction_ltr))
                        .text_shaping(shaping_for(s.direction_ltr))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                    radio(bidi_text(s.direction_rtl), "rtl", Some(dir_selected), |_| Message::SettingsUiDirectionChanged("rtl".to_string()))
                        .font(ui_font_for(s.direction_rtl))
                        .text_shaping(shaping_for(s.direction_rtl))
                        .text_size(14)
                        .size(15)
                        .spacing(8),
                ]
                .spacing(6)
                .align_x(Alignment::Start),
            )
            .width(Length::Fill)
            .padding([8, 14])
            .style(card_style);

            let show_achievements_cb = checkbox(
                bidi_text(s.achievements_cb),
                state.show_achievements_in_ui,
            )
            .font(ui_font_for(s.achievements_cb))
            .text_shaping(shaping_for(s.achievements_cb))
            .text_size(14)
            .on_toggle(Message::SettingsShowAchievementsInUiChanged)
            .size(16);

            let show_toasts_cb = checkbox(
                bidi_text(s.toasts_cb),
                state.show_toasts,
            )
            .font(ui_font_for(s.toasts_cb))
            .text_shaping(shaping_for(s.toasts_cb))
            .text_size(14)
            .on_toggle(Message::SettingsShowToastsChanged)
            .size(16);

            let visibility_group = container(
                column![
                    show_achievements_cb,
                    show_toasts_cb,
                ]
                .spacing(8)
                .align_x(Alignment::Start),
            )
            .width(Length::Fill)
            .padding([8, 14])
            .style(card_style);

            scrollable(
                column![
                    container(section_header(s.display_header))
                        .width(Length::Fill)
                        .align_x(align_start(dir)),
                    Space::with_height(10),
                    row_dir(
                        vec![
                            text("\u{f1ab}").font(NERD_FONT_MONO).size(14).color(theme::overlay0()).into(),
                            Space::with_width(6).into(),
                            field_label(s.language_label),
                            Space::with_width(Length::Fill).into(),
                        ],
                        dir,
                    ).align_y(Alignment::Center).width(Length::Fill),
                    Space::with_height(5),
                    lang_group,
                    Space::with_height(12),
                    row_dir(
                        vec![
                            text("\u{f036}").font(NERD_FONT_MONO).size(14).color(theme::overlay0()).into(),
                            Space::with_width(6).into(),
                            field_label(s.direction_label),
                            Space::with_width(8).into(),
                            dir_pill.into(),
                            Space::with_width(Length::Fill).into(),
                        ],
                        dir,
                    ).align_y(Alignment::Center).width(Length::Fill),
                    Space::with_height(5),
                    dir_group,
                    Space::with_height(12),
                    row_dir(
                        vec![
                            text("Aa").font(ui_font_bold()).size(14).color(theme::overlay0()).into(),
                            Space::with_width(6).into(),
                            field_label(s.ui_scale),
                            Space::with_width(Length::Fill).into(),
                        ],
                        dir,
                    ).align_y(Alignment::Center).width(Length::Fill),
                    Space::with_height(5),
                    row_dir(
                        vec![scale_slider.into(), Space::with_width(12).into(), scale_label.into()],
                        dir,
                    ).align_y(Alignment::Center).width(Length::Fill),
                    Space::with_height(12),
                    row_dir(
                        vec![
                            text("\u{f053f}").font(NERD_FONT_MONO).size(14).color(theme::overlay0()).into(),
                            Space::with_width(6).into(),
                            field_label(s.achievements_vis),
                            Space::with_width(Length::Fill).into(),
                        ],
                        dir,
                    ).align_y(Alignment::Center).width(Length::Fill),
                    Space::with_height(5),
                    visibility_group,
                ]
                .width(Length::Fill)
                .spacing(0)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 18.0,
                    bottom: 8.0,
                    left: if dir { 4.0 } else { 0.0 },
                }),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }

        SettingsTab::Fonts => {
            let installed: &[FontInfo] = if installed_fonts().is_empty() {
                fallback_fonts()
            } else {
                installed_fonts()
            };

            let uncovered: Vec<ScriptClass> = ALL_SCRIPT_CLASSES
                .iter()
                .copied()
                .filter(|c| !installed.iter().any(|f| f.classes.contains(c)))
                .collect();

            let search_lc = state.font_search.trim().to_lowercase();
            let filtered: Vec<&FontInfo> = installed
                .iter()
                .filter(|f| {
                    if !search_lc.is_empty() {
                        f.family.to_lowercase().contains(&search_lc)
                    } else {
                        !f.classes.is_empty()
                            || f.family == state.font_family
                            || crate::ui::icons::AVAILABLE_FONT_FAMILIES.contains(&f.family.as_str())
                    }
                })
                .collect();

            let font_search_input = text_input("Search installed fonts...", &state.font_search)
                .on_input(Message::SettingsFontSearchChanged)
                .padding(8)
                .size(12)
                .width(Length::Fill);

            let mut font_list = column![].width(Length::Fill).spacing(3).padding(iced::Padding {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 0.0,
            });
            for info in &filtered {
                let is_primary = info.family == state.font_family;
                let name_color = if is_primary { theme::accent() } else { theme::text() };

                let mut sorted_classes = info.classes.clone();
                sorted_classes.sort_by_key(|c| if *c == ScriptClass::Arabic { 0 } else { 1 });

                let mut badge_row = row![].spacing(4).align_y(Alignment::Center);
                let max_badges = 3;
                for class in sorted_classes.iter().take(max_badges) {
                    badge_row = badge_row.push(script_badge(*class));
                }
                if sorted_classes.len() > max_badges {
                    badge_row = badge_row.push(
                        container(
                            text(format!("+{}", sorted_classes.len() - max_badges))
                                .size(9)
                                .font(ui_font_bold())
                                .color(theme::subtext())
                        )
                        .padding([2, 4])
                        .style(|_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(theme::surface0())),
                            border: iced::Border {
                                radius: 3.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                    );
                }
                if sorted_classes.is_empty() {
                    badge_row = badge_row.push(
                        text("Latin only").size(10).color(theme::overlay0())
                    );
                }

                let primary_pill: Element<'a, Message> = if is_primary {
                    container(
                        text("ACTIVE")
                            .size(9)
                            .font(ui_font_bold())
                            .color(theme::base())
                    )
                    .padding([2, 6])
                    .style(|_| iced::widget::container::Style {
                        background: Some(iced::Background::Color(theme::accent())),
                        border: iced::Border { radius: 3.0.into(), ..Default::default() },
                        ..Default::default()
                    })
                    .into()
                } else {
                    Space::with_width(0).into()
                };

                let in_chain = state.font_fallback.contains(&info.family);
                let action_btn: Element<'a, Message> = if in_chain {
                    container(
                        text("in chain")
                            .size(10)
                            .color(theme::overlay0())
                    )
                    .width(Length::Fixed(72.0))
                    .center_x(Length::Fixed(72.0))
                    .padding([3, 6])
                    .into()
                } else {
                    button(
                        text("+ Fallback")
                            .size(10)
                            .font(ui_font_bold())
                            .color(theme::accent())
                    )
                    .on_press(Message::SettingsFontFallbackAdd(info.family.clone()))
                    .width(Length::Fixed(72.0))
                    .padding([3, 6])
                    .style(theme::secondary_button)
                    .into()
                };

                font_list = font_list.push(
                    button(
                        row![
                            container(
                                text(info.family.clone())
                                    .font(ui_font())
                                    .size(13)
                                    .color(name_color)
                                    .wrapping(text::Wrapping::None)
                            )
                            .width(Length::FillPortion(4))
                            .clip(true),
                            primary_pill,
                            Space::with_width(8),
                            container(badge_row)
                                .width(Length::FillPortion(3))
                                .clip(true),
                            Space::with_width(8),
                            action_btn,
                        ]
                        .width(Length::Fill)
                        .align_y(Alignment::Center)
                        .padding([6, 10]),
                    )
                    .on_press(Message::SettingsFontFamilyChanged(info.family.clone()))
                    .width(Length::Fill)
                    .style(move |_t: &iced::Theme, status: iced::widget::button::Status| {
                        let hovered = status == iced::widget::button::Status::Hovered
                            || status == iced::widget::button::Status::Pressed;
                        iced::widget::button::Style {
                            background: if is_primary {
                                Some(iced::Background::Color(theme::with_alpha(theme::accent(), 0.12)))
                            } else if hovered {
                                Some(iced::Background::Color(theme::surface0()))
                            } else {
                                None
                            },
                            text_color: name_color,
                            border: iced::Border {
                                color: if is_primary { theme::accent() } else { iced::Color::TRANSPARENT },
                                width: if is_primary { 1.0 } else { 0.0 },
                                radius: 4.0.into(),
                            },
                            ..Default::default()
                        }
                    }),
                );
            }
            if filtered.is_empty() {
                font_list = font_list.push(
                    text("No installed fonts match your search.").size(12).color(theme::overlay0()),
                );
            }

            let primary_path = installed
                .iter()
                .find(|f| f.family == state.font_family)
                .map(|f| f.path.display().to_string())
                .unwrap_or_default();

            let half = (ALL_SCRIPT_CLASSES.len() + 1) / 2;
            let mut legend_left = column![].spacing(3);
            let mut legend_right = column![].spacing(3);
            for (i, class) in ALL_SCRIPT_CLASSES.iter().enumerate() {
                let entry: Element<'a, Message> = row![
                    script_badge(*class),
                    Space::with_width(6),
                    text(class.label()).size(11).color(theme::subtext()),
                ]
                .align_y(Alignment::Center)
                .into();
                if i < half {
                    legend_left = legend_left.push(entry);
                } else {
                    legend_right = legend_right.push(entry);
                }
            }
            let legend = row![legend_left, Space::with_width(24), legend_right]
                .align_y(Alignment::Start);

            let add_options: Vec<String> = installed
                .iter()
                .map(|f| f.family.clone())
                .filter(|f| !state.font_fallback.contains(f))
                .collect();
            let add_pick = pick_list(
                add_options,
                None::<String>,
                Message::SettingsFontFallbackAdd,
            )
            .placeholder("Add a font to fallback chain...")
            .padding(7)
            .width(Length::Fill);

            let apply_btn = button(
                row![
                    text(ICON_CHECK).font(NERD_FONT_MONO).size(12),
                    Space::with_width(6),
                    text("Auto-Suggest Chain").size(12).font(ui_font_bold()),
                ].align_y(Alignment::Center)
            )
            .on_press(Message::SettingsFontFallbackApplySuggested)
            .padding([7, 14])
            .style(theme::secondary_button);

            let mut chain_col = column![
                row![add_pick, Space::with_width(8), apply_btn].align_y(Alignment::Center),
                Space::with_height(10),
            ]
            .width(Length::Fill)
            .spacing(4);

            if state.font_fallback.is_empty() {
                chain_col = chain_col.push(
                    container(
                        text("Automatic Fallback Mode: omaTUNES will automatically select the best installed font for each script (CJK, Korean, Arabic, Cyrillic, Emoji).")
                            .size(11)
                            .color(theme::subtext())
                    )
                    .width(Length::Fill)
                    .padding([8, 12])
                    .style(|_| iced::widget::container::Style {
                        background: Some(iced::Background::Color(theme::surface0())),
                        border: iced::Border { radius: 4.0.into(), ..Default::default() },
                        ..Default::default()
                    })
                );
            } else {
                for (i, family) in state.font_fallback.iter().enumerate() {
                    let family_info = installed.iter().find(|f| &f.family == family);
                    let mut chain_badges = row![].spacing(3).align_y(Alignment::Center);
                    if let Some(info) = family_info {
                        let mut sorted = info.classes.clone();
                        sorted.sort_by_key(|c| if *c == ScriptClass::Arabic { 0 } else { 1 });
                        for class in sorted.iter().take(3) {
                            chain_badges = chain_badges.push(script_badge(*class));
                        }
                        if sorted.len() > 3 {
                            chain_badges = chain_badges.push(
                                text(format!("+{}", sorted.len() - 3))
                                    .size(9)
                                    .color(theme::subtext())
                            );
                        }
                    }

                    chain_col = chain_col.push(
                        container(
                            row![
                                text(format!("{}.", i + 1)).size(11).font(ui_font_bold()).color(theme::accent()).width(Length::Fixed(22.0)),
                                container(
                                    text(family.clone())
                                        .font(ui_font())
                                        .size(12)
                                        .color(theme::text())
                                        .wrapping(text::Wrapping::None)
                                )
                                .width(Length::FillPortion(4))
                                .clip(true),
                                container(chain_badges)
                                    .width(Length::FillPortion(3))
                                    .clip(true),
                                Space::with_width(6),
                                icon_button(ICON_SORT_UP, Message::SettingsFontFallbackMove(i, true)),
                                icon_button(ICON_SORT_DOWN, Message::SettingsFontFallbackMove(i, false)),
                                icon_button(ICON_TIMES, Message::SettingsFontFallbackRemove(i)),
                            ]
                            .width(Length::Fill)
                            .align_y(Alignment::Center)
                            .spacing(4)
                            .padding([4, 8])
                        )
                        .width(Length::Fill)
                        .style(|_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(theme::surface0())),
                            border: iced::Border { radius: 4.0.into(), ..Default::default() },
                            ..Default::default()
                        })
                    );
                }
            }

            let sample_segments: &[&str] = &[
                "English",
                "العربية",
                "音楽",
                "한글",
                "Привет",
                "♫",
                "\u{1F600}",
            ];
            let sample_text = "English • العربية • 音楽 • 한글 • Привет • ♫ • \u{1F600}";
            let missing = crate::font_index::missing_scripts(sample_text, &state.font_family);
            let mut sample_row = row![].spacing(8).align_y(Alignment::Center);
            for (idx, seg) in sample_segments.iter().enumerate() {
                if idx > 0 {
                    sample_row = sample_row.push(text("•").size(12).color(theme::overlay0()));
                }
                sample_row = sample_row.push(
                    text(bidi_text(seg))
                        .font(ui_font_for(seg))
                        .shaping(shaping_for(seg))
                        .size(15)
                        .color(theme::text())
                );
            }
            let sample_render = container(sample_row)
                .width(Length::Fill)
                .padding([8, 12])
                .clip(true)
                .style(|_| iced::widget::container::Style {
                    background: Some(iced::Background::Color(theme::base())),
                    border: iced::Border {
                        color: theme::surface0(),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    ..Default::default()
                });

            let sample_caption: Element<'a, Message> = if missing.is_empty() {
                text("All scripts covered by primary font.").size(11).color(theme::green()).into()
            } else {
                let names: Vec<String> = missing.iter().map(|c| c.label().to_string()).collect();
                let mut msg = format!(
                    "Fallback active for: {}.",
                    names.join(", ")
                );
                for c in &missing {
                    if uncovered.contains(c) {
                        msg.push_str(&format!(" (No font installed for {}.)", c.label()));
                    }
                }
                text(msg).size(11).color(theme::yellow()).into()
            };

            scrollable(
                column![
                    section_header("Typography & Font Fallback"),
                    Space::with_height(12),
                    field_label("Primary Interface Font"),
                    if !primary_path.is_empty() {
                        container(
                            text(format!("File: {primary_path}"))
                                .size(10)
                                .color(theme::overlay0())
                                .wrapping(text::Wrapping::None)
                        )
                        .width(Length::Fill)
                        .clip(true)
                    } else {
                        container(Space::with_height(0))
                    },
                    Space::with_height(6),
                    font_search_input,
                    Space::with_height(6),
                    container(
                        scrollable(font_list)
                            .width(Length::Fill)
                            .height(Length::Fixed(170.0))
                    )
                    .width(Length::Fill)
                    .padding(4)
                    .style(|_| iced::widget::container::Style {
                        background: Some(iced::Background::Color(theme::base())),
                        border: iced::Border {
                            color: theme::surface0(),
                            width: 1.0,
                            radius: 6.0.into(),
                        },
                        ..Default::default()
                    }),
                    Space::with_height(16),
                    field_label("Fallback Priority Chain"),
                    Space::with_height(4),
                    text("When the primary font lacks a glyph, fallback fonts are consulted in order:")
                        .size(11)
                        .color(theme::overlay0()),
                    Space::with_height(6),
                    chain_col,
                    Space::with_height(16),
                    field_label("Live Multilingual Preview"),
                    Space::with_height(6),
                    sample_render,
                    Space::with_height(4),
                    sample_caption,
                    Space::with_height(16),
                    field_label("Supported Script Coverage"),
                    Space::with_height(6),
                    legend,
                ]
                .width(Length::Fill)
                .spacing(0)
                .padding(padding_se(0.0, 10.0, 4.0, 0.0, dir)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }

        SettingsTab::Theme => {
            let source_pick = pick_list(
                theme_sources,
                Some(state.theme_source.clone()),
                Message::SettingsThemeSourceChanged,
            )
            .padding(8)
            .width(Length::Fill);

            let mut theming_col = column![
                section_header("Theme"),
                Space::with_height(16),
                row![
                    text(ICON_PALETTE).font(NERD_FONT_MONO).size(14).color(theme::overlay0()),
                    Space::with_width(6),
                    field_label("Theme Source"),
                ].align_y(Alignment::Center),
                Space::with_height(6),
                source_pick,
            ]
            .spacing(0);

            if state.theme_source == "Preset" {
                let preset_pick = pick_list(
                    presets,
                    Some(state.theme_preset.clone()),
                    Message::SettingsThemePresetChanged,
                )
                .padding(8)
                .width(Length::Fill);

                theming_col = theming_col.push(Space::with_height(12));
                theming_col = theming_col.push(field_label("Preset Theme"));
                theming_col = theming_col.push(Space::with_height(6));
                theming_col = theming_col.push(preset_pick);
            }

            if state.theme_source == "Custom" {
                let render_field = |label: &'static str, token: &'static str, hex_val: &'a str| -> Element<'a, Message> {
                    let parsed_color = crate::ui::theme::hex_to_color(hex_val).unwrap_or(iced::Color::TRANSPARENT);
                    let has_error = state.custom_validation_errors.contains_key(token);
                    let is_expanded = state.color_picker_token.as_deref() == Some(token);
                    let picker_r = state.color_picker_r;
                    let picker_g = state.color_picker_g;
                    let picker_b = state.color_picker_b;

                    let swatch = container(Space::new(Length::Fixed(18.0), Length::Fixed(18.0)))
                        .style(move |_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(parsed_color)),
                            border: iced::Border {
                                color: if has_error { theme::red() } else if is_expanded { theme::accent() } else { theme::surface0() },
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            ..Default::default()
                        })
                        .width(18.0)
                        .height(18.0);

                    let swatch_btn = button(swatch)
                        .on_press(Message::SettingsColorPickerToggle(token.to_string()))
                        .padding(0)
                        .style(|_, _| iced::widget::button::Style {
                            background: None,
                            border: iced::Border { width: 0.0, ..Default::default() },
                            shadow: iced::Shadow::default(),
                            text_color: iced::Color::TRANSPARENT,
                        });

                    let input = text_input("#RRGGBB", hex_val)
                        .on_input(move |v| Message::SettingsCustomColorChanged(token.to_string(), v))
                        .padding(6)
                        .size(12)
                        .width(Length::Fill);

                    let label_col = text(label)
                        .size(12)
                        .width(140)
                        .color(if has_error { theme::red() } else { theme::text() });

                    let picker: Element<'a, Message> = if is_expanded {
                        column![
                            Space::with_height(4),
                            row![
                                text("R").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, picker_r, move |v| Message::SettingsColorPickerRChanged(v))
                                    .width(Length::Fill),
                                text(format!("{}", picker_r.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                            row![
                                text("G").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, picker_g, move |v| Message::SettingsColorPickerGChanged(v))
                                    .width(Length::Fill),
                                text(format!("{}", picker_g.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                            row![
                                text("B").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, picker_b, move |v| Message::SettingsColorPickerBChanged(v))
                                    .width(Length::Fill),
                                text(format!("{}", picker_b.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                        ].spacing(2).padding(iced::Padding { top: 2.0, right: 0.0, bottom: 0.0, left: 0.0 }).into()
                    } else {
                        Space::with_height(0).into()
                    };

                    column![
                        row![
                            label_col,
                            input,
                            Space::with_width(8),
                            swatch_btn,
                        ]
                        .align_y(Alignment::Center),
                        if has_error {
                            let err_row: Element<'a, Message> = row![
                                Space::with_width(148),
                                text("Invalid hex (#RRGGBB)").size(10).color(theme::red()),
                            ].into();
                            err_row
                        } else {
                            Space::with_height(0).into()
                        },
                        picker,
                    ]
                    .spacing(1)
                    .into()
                };

                let render_derived_swatch = |label: &'static str, hex_val: &'a str| -> Element<'a, Message> {
                    let parsed_color = crate::ui::theme::hex_to_color(hex_val).unwrap_or(iced::Color::TRANSPARENT);
                    let swatch = container(Space::new(Length::Fixed(18.0), Length::Fixed(18.0)))
                        .style(move |_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(parsed_color)),
                            border: iced::Border {
                                color: theme::surface0(),
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            ..Default::default()
                        })
                        .width(18.0)
                        .height(18.0);

                    let value_display = text(format!("{} (derived)", hex_val))
                        .size(11)
                        .font(ui_font_bold())
                        .color(theme::overlay0());

                    let label_col = text(label)
                        .size(12)
                        .width(140)
                        .color(theme::subtext());

                    row![
                        label_col,
                        value_display,
                        Space::with_width(Length::Fill),
                        swatch,
                    ]
                    .align_y(Alignment::Center)
                    .into()
                };

                theming_col = theming_col.push(Space::with_height(12));
                theming_col = theming_col.push(field_label("Custom Theme Palette"));
                theming_col = theming_col.push(Space::with_height(8));
                theming_col = theming_col.push(render_field("Background", "base", &state.custom_theme.base));
                theming_col = theming_col.push(render_derived_swatch("Background (Deep)", &state.custom_theme.mantle));
                theming_col = theming_col.push(render_derived_swatch("Panel Background", &state.custom_theme.surface0));
                theming_col = theming_col.push(render_field("Primary Text", "text", &state.custom_theme.text));
                theming_col = theming_col.push(render_derived_swatch("Secondary Text", &state.custom_theme.subtext));
                theming_col = theming_col.push(render_derived_swatch("Muted / Icons", &state.custom_theme.overlay0));
                theming_col = theming_col.push(render_field("Accent", "accent", &state.custom_theme.accent));
                theming_col = theming_col.push(render_field("Green", "green", &state.custom_theme.green));
                theming_col = theming_col.push(render_field("Red", "red", &state.custom_theme.red));
                theming_col = theming_col.push(render_field("Yellow", "yellow", &state.custom_theme.yellow));
                theming_col = theming_col.push(render_field("Blue", "blue", &state.custom_theme.blue));

                let warnings = crate::ui::theme::check_custom_contrast_warnings(&state.custom_theme);
                if !warnings.is_empty() {
                    let mut warning_list = column![
                        text("Poor Contrast Detected:")
                            .size(11)
                            .font(ui_font_bold())
                            .color(theme::yellow()),
                        Space::with_height(2),
                    ]
                    .spacing(2);

                    for (name, cr, target) in warnings {
                        warning_list = warning_list.push(
                            text(format!("• {} ratio is {:.2} (aim for ≥ {:.1})", name, cr, target))
                                .size(11)
                                .color(theme::subtext()),
                        );
                    }

                    let warning_banner = container(warning_list)
                        .width(Length::Fill)
                        .padding(8)
                        .style(|_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(theme::with_alpha(theme::yellow(), 0.08))),
                            border: iced::Border {
                                color: theme::yellow(),
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            ..Default::default()
                        });

                    theming_col = theming_col.push(Space::with_height(10));
                    theming_col = theming_col.push(warning_banner);
                }
            }

            scrollable(
                column![theming_col]
                    .width(Length::Fill)
                    .spacing(0)
                    .padding(padding_se(0.0, 10.0, 4.0, 0.0, dir)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }

        SettingsTab::Visualizer => {
            let sensitivity_val = state.visualizer_sensitivity;
            let sensitivity_label = format!("{:.1}x ({})", sensitivity_val, match sensitivity_val {
                v if v < 0.6 => "Subtle",
                v if v < 1.4 => "Dynamic",
                _ => "High Energy",
            });
            let sensitivity_slider = slider(0.2_f32..=2.5_f32, sensitivity_val, Message::SettingsVisualizerSensitivityChanged).step(0.1_f32);

            let shift_val = state.color_shift_speed;
            let shift_label = format!("{:.1}x ({})", shift_val, match shift_val {
                v if v < 0.1 => "Static Theme Colors",
                v if v < 1.2 => "Smooth Spectrum Shift",
                _ => "Fast Spectrum Shift",
            });
            let shift_slider = slider(0.0_f32..=2.0_f32, shift_val, Message::SettingsColorShiftSpeedChanged).step(0.1_f32);

            let mode_names = vec![
                "0: Mirrored Spectrograph",
                "1: Radial Pulse",
                "2: Liquid Ribbon",
                "3: Particle Constellation",
                "4: Depth Tunnel",
                "5: Rolling Plains",
                "6: Kaleidoscope Mirror",
                "7: Cosmic Aurora",
                "8: Retro Synthwave Horizon",
            ];

            let selected_mode_name = mode_names.get(state.selected_visualizer_settings_mode.min(8)).cloned();

            let mode_picker = pick_list(
                mode_names,
                selected_mode_name,
                |chosen| {
                    let idx = match chosen {
                        "0: Mirrored Spectrograph" => 0,
                        "1: Radial Pulse" => 1,
                        "2: Liquid Ribbon" => 2,
                        "3: Particle Constellation" => 3,
                        "4: Depth Tunnel" => 4,
                        "5: Rolling Plains" => 5,
                        "6: Kaleidoscope Mirror" => 6,
                        "7: Cosmic Aurora" => 7,
                        "8: Retro Synthwave Horizon" => 8,
                        _ => 0,
                    };
                    Message::SettingsVisualizerSettingsModeSelected(idx)
                }
            );

            // Background Mode Pick List (Theme, Custom RGB, Muted Reactive)
            let bg_modes = vec![
                "Theme Default (Transparent)",
                "Custom RGB Color",
                "Muted Reactive Pulse",
            ];
            let current_bg_mode_name = match state.visualizer_bg_mode {
                1 => "Custom RGB Color",
                2 => "Muted Reactive Pulse",
                _ => "Theme Default (Transparent)",
            };

            let bg_mode_picker = pick_list(
                bg_modes,
                Some(current_bg_mode_name),
                |chosen| {
                    let idx = match chosen {
                        "Custom RGB Color" => 1,
                        "Muted Reactive Pulse" => 2,
                        _ => 0,
                    };
                    Message::SettingsVisualizerBgModeChanged(idx)
                }
            );

            // Contextual mode-specific settings
            let mode_settings_panel: Element<'static, Message> = match state.selected_visualizer_settings_mode {
                0 => {
                    let bar_cnt = state.spectrograph_bar_count;
                    let bar_slider = slider(10.0_f32..=144.0_f32, bar_cnt as f32, |val| Message::SettingsSpectrographBarCountChanged(val as usize)).step(2.0_f32);
                    column![
                        field_label("Spectrograph Bar Count (10 - 144)"),
                        row![text(format!("{} spectrum bars", bar_cnt)).size(13).color(theme::text())],
                        Space::with_height(4),
                        bar_slider,
                        Space::with_height(6),
                        text("Floating peak limiters bounce under simulated gravity and dynamically match zenith bar height color.").size(12).color(theme::subtext()),
                    ].spacing(4).into()
                }
                1 => {
                    let trail_val = state.ghost_trail_length;
                    let trail_slider = slider(2.0_f32..=16.0_f32, trail_val as f32, |val| Message::SettingsGhostTrailLengthChanged(val as usize)).step(1.0_f32);
                    column![
                        field_label("Radial Pulse Shockwave Ring Trails"),
                        row![text(format!("{} trailing shockwaves", trail_val)).size(13).color(theme::text())],
                        Space::with_height(4),
                        trail_slider,
                    ].spacing(4).into()
                }
                2 => {
                    let trail_val = state.ghost_trail_length;
                    let trail_slider = slider(2.0_f32..=16.0_f32, trail_val as f32, |val| Message::SettingsGhostTrailLengthChanged(val as usize)).step(1.0_f32);
                    column![
                        field_label("Liquid Ribbon Stream Layering"),
                        row![text(format!("{} ghost ribbon frames", trail_val)).size(13).color(theme::text())],
                        Space::with_height(4),
                        trail_slider,
                    ].spacing(4).into()
                }
                3 => {
                    let trail_val = state.ghost_trail_length;
                    let trail_slider = slider(2.0_f32..=16.0_f32, trail_val as f32, |val| Message::SettingsGhostTrailLengthChanged(val as usize)).step(1.0_f32);
                    column![
                        field_label("Particle Constellation Trail Persistence"),
                        row![text(format!("{} trail nodes", trail_val)).size(13).color(theme::text())],
                        Space::with_height(4),
                        trail_slider,
                        Space::with_height(6),
                        text("Renders 3x Lissajous winding loops with 120px node reach.").size(12).color(theme::subtext()),
                    ].spacing(4).into()
                }
                4 => {
                    let warp_speed = state.depth_warp_speed;
                    let warp_slider = slider(0.2_f32..=2.5_f32, warp_speed, Message::SettingsDepthWarpSpeedChanged).step(0.1_f32);
                    column![
                        field_label("Hyperdrive Warp Speed"),
                        row![text(format!("{:.1}x forward velocity", warp_speed)).size(13).color(theme::text())],
                        Space::with_height(4),
                        warp_slider,
                        Space::with_height(6),
                        text("Renders unconstrained forward perspective expanding beyond visualizer bounds.").size(12).color(theme::subtext()),
                    ].spacing(4).into()
                }
                5 => {
                    let decay_val = state.ghost_decay;
                    let decay_slider = slider(0.1_f32..=0.9_f32, decay_val, Message::SettingsGhostDecayChanged).step(0.05_f32);
                    column![
                        field_label("3D Wireframe Grid Fade Decay"),
                        row![text(format!("{:.2} grid decay", decay_val)).size(13).color(theme::text())],
                        Space::with_height(4),
                        decay_slider,
                    ].spacing(4).into()
                }
                6 => {
                    let axes_val = state.kaleidoscope_axes;
                    let axes_slider = slider(4.0_f32..=16.0_f32, axes_val as f32, |val| Message::SettingsKaleidoscopeAxesChanged(val as usize)).step(2.0_f32);
                    column![
                        field_label("Kaleidoscope Mirror Symmetry Axes"),
                        row![text(format!("{} symmetry axes", axes_val)).size(13).color(theme::text())],
                        Space::with_height(4),
                        axes_slider,
                    ].spacing(4).into()
                }
                7 => {
                    let aurora_presets = vec![
                        "Emerald Glow & Aurora Magenta",
                        "Solar Flare (Warm Orange & Gold)",
                        "Polar Pink & Ice Blue",
                    ];
                    let current_aurora_name = match state.aurora_preset {
                        1 => "Solar Flare (Warm Orange & Gold)",
                        2 => "Polar Pink & Ice Blue",
                        _ => "Emerald Glow & Aurora Magenta",
                    };

                    let aurora_picker = pick_list(
                        aurora_presets,
                        Some(current_aurora_name),
                        |chosen| {
                            let idx = match chosen {
                                "Solar Flare (Warm Orange & Gold)" => 1,
                                "Polar Pink & Ice Blue" => 2,
                                _ => 0,
                            };
                            Message::SettingsAuroraPresetChanged(idx)
                        }
                    );

                    column![
                        field_label("Cosmic Aurora Color Palette Theme"),
                        aurora_picker,
                    ].spacing(4).into()
                }
                8 => {
                    column![
                        field_label("Retro Synthwave Horizon Aesthetics"),
                        text("Featured: 3-stop sky gradient, static valley notch mountains, true sun cutouts, & matched magenta grid.").size(13).color(theme::subtext()),
                    ].spacing(4).into()
                }
                _ => {
                    column![
                        field_label("General Mode Settings"),
                        text("Uses global reaction sensitivity & spectrum color shift.").size(13).color(theme::subtext()),
                    ].spacing(4).into()
                }
            };

            let panel = column![
                section_header("Visualizer Global & Mode Settings"),
                Space::with_height(16),

                field_label("Reaction Intensity / Sensitivity"),
                row![text(sensitivity_label).size(13).color(theme::text())],
                Space::with_height(4),
                sensitivity_slider,

                Space::with_height(16),
                field_label("Spectrum Color Shift Speed"),
                row![text(shift_label).size(13).color(theme::text())],
                Space::with_height(4),
                shift_slider,

                Space::with_height(16),
                field_label("Visualizer Background Mode"),
                bg_mode_picker,
                if state.visualizer_bg_mode == 1 {
                    let bg_hex = &state.visualizer_bg_color;
                    let parsed = crate::ui::theme::hex_to_color(bg_hex).unwrap_or(iced::Color::from_rgb(0.06, 0.06, 0.10));
                    let is_expanded = state.color_picker_token.as_deref() == Some("visualizer_bg");
                    let (pr, pg, pb) = if is_expanded {
                        (state.color_picker_r, state.color_picker_g, state.color_picker_b)
                    } else {
                        ((parsed.r * 255.0).round(), (parsed.g * 255.0).round(), (parsed.b * 255.0).round())
                    };

                    let swatch = container(Space::new(Length::Fixed(20.0), Length::Fixed(20.0)))
                        .style(move |_| iced::widget::container::Style {
                            background: Some(iced::Background::Color(parsed)),
                            border: iced::Border {
                                color: if is_expanded { theme::accent() } else { theme::surface0() },
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            ..Default::default()
                        })
                        .width(20.0)
                        .height(20.0);

                    let swatch_btn = button(swatch)
                        .on_press(Message::SettingsColorPickerToggle("visualizer_bg".to_string()))
                        .padding(0)
                        .style(|_, _| iced::widget::button::Style {
                            background: None,
                            border: iced::Border { width: 0.0, ..Default::default() },
                            shadow: iced::Shadow::default(),
                            text_color: iced::Color::TRANSPARENT,
                        });

                    let bg_input = text_input("#RRGGBB", bg_hex)
                        .on_input(|v| Message::SettingsVisualizerBgColorChanged(v))
                        .padding(6)
                        .size(12)
                        .width(Length::Fixed(120.0));

                    let bg_picker_ui: Element<'static, Message> = if is_expanded {
                        column![
                            Space::with_height(4),
                            row![
                                text("R").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, pr, Message::SettingsColorPickerRChanged).width(Length::Fill),
                                text(format!("{}", pr.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                            row![
                                text("G").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, pg, Message::SettingsColorPickerGChanged).width(Length::Fill),
                                text(format!("{}", pg.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                            row![
                                text("B").size(11).width(14).color(theme::subtext()),
                                slider(0.0..=255.0, pb, Message::SettingsColorPickerBChanged).width(Length::Fill),
                                text(format!("{}", pb.round() as u8)).size(11).width(24).color(theme::text()),
                            ].spacing(6).align_y(Alignment::Center),
                        ].spacing(4).into()
                    } else {
                        Space::with_height(0).into()
                    };

                    let bg_block: Element<'static, Message> = column![
                        Space::with_height(6),
                        row![
                            text("Custom RGB Color:").size(12).color(theme::text()),
                            Space::with_width(12),
                            bg_input,
                            Space::with_width(8),
                            swatch_btn,
                        ].align_y(Alignment::Center),
                        bg_picker_ui,
                    ].into();
                    bg_block
                } else {
                    column![].into()
                },

                Space::with_height(20),
                section_header("Customize Mode Parameters"),
                Space::with_height(8),
                field_label("Select Visualizer Mode to Customize"),
                mode_picker,
                Space::with_height(12),
                mode_settings_panel,
            ]
            .spacing(4)
            .width(Length::Fill);

            scrollable(panel).width(Length::Fill).height(Length::Fill).into()
        }

        SettingsTab::Shortcuts => {
            let row_item = |keys: &'static str, desc: &'static str| {
                row![
                    text(keys)
                        .width(Length::Fixed(130.0))
                        .font(ui_font_bold())
                        .color(theme::accent())
                        .size(13),
                    text(desc).color(theme::text()).size(13),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
            };

            scrollable(
                column![
                    section_header("Keyboard Shortcuts"),
                    Space::with_height(16),
                    row_item("Space", "Play / Pause / Play Selected Track"),
                    row_item("N", "Next Track"),
                    row_item("P", "Previous Track"),
                    row_item("L / F", "Like / Unlike Song"),
                    row_item("E", "Edit Metadata Tags"),
                    row_item("C", "Create Custom Playlist"),
                    row_item("A", "Add Current Song to Playlist"),
                    row_item("Arrow Up/Down", "Navigate Lists (Sidebar/Tracks)"),
                    row_item("F5", "Rescan Music Library Folder"),
                    row_item("+ / -", "Increase / Decrease Volume"),
                    row_item("] / [", "Increase / Decrease Scaling"),
                    row_item("Right/Left", "Seek Forward / Backward"),
                    row_item("Tab", "Focus next field / cycle ID3 inputs"),
                    row_item("Shift + Tab", "Cycle ID3 input backwards"),
                    row_item("/", "Focus song search input"),
                ]
                .width(Length::Fill)
                .spacing(8)
                .padding(padding_se(0.0, 10.0, 4.0, 0.0, dir)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }
    };

    // ── Divider between nav and content ──────────────────────────────────────
    let divider = container(Space::with_width(0))
        .width(1)
        .height(Length::Fill)
        .style(|_| iced::widget::container::Style {
            background: Some(iced::Background::Color(theme::surface0())),
            ..Default::default()
        });

    // ── Save / Cancel bar ─────────────────────────────────────────────────────
    let mut has_contrast_warning = false;
    if state.theme_source == "Custom" {
        has_contrast_warning = !crate::ui::theme::check_custom_contrast_warnings(&state.custom_theme).is_empty();
    }

    let save_label = if has_contrast_warning {
        if state.confirm_save_anyway {
            "Confirm Save Anyway"
        } else {
            "Save Settings (Low Contrast)"
        }
    } else {
        s.save
    };

    let save_btn = button(
        row![
            text(ICON_CHECK).font(NERD_FONT_MONO).size(13).color(theme::base()),
            Space::with_width(6),
            text(bidi_text(save_label))
                .size(14)
                .font(ui_font_for_bold(save_label))
                .shaping(shaping_for(save_label))
                .color(theme::base()),
        ]
        .align_y(Alignment::Center)
    )
        .on_press(Message::SettingsSave)
        .padding([10, 22])
        .style(move |t, s| {
            if has_contrast_warning {
                let mut style = theme::primary_button(t, s);
                style.background = Some(iced::Background::Color(theme::yellow()));
                style.text_color = theme::base();
                style
            } else {
                theme::primary_button(t, s)
            }
        });

    let cancel_btn = button(
        row![
            text(ICON_TIMES).font(NERD_FONT_MONO).size(13).color(theme::text()),
            Space::with_width(6),
            text(bidi_text(s.cancel))
                .size(14)
                .font(ui_font_for(s.cancel))
                .shaping(shaping_for(s.cancel))
                .color(theme::text()),
        ]
        .align_y(Alignment::Center)
    )
        .on_press(Message::CloseSettings)
        .padding([10, 22])
        .style(theme::secondary_button);

    // Keep Cancel on the left and Save on the right in both LTR and RTL so
    // muscle memory never hits Cancel/Abort in the Save spot.
    let buttons = row![
        cancel_btn,
        Space::with_width(Length::Fill),
        save_btn,
    ]
    .width(Length::Fill)
    .align_y(Alignment::Center);

    // ── Assemble dialog ───────────────────────────────────────────────────────
    let content_box = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);

    let body = container(
        row_dir(
            vec![
                nav.into(),
                divider.into(),
                Space::with_width(12).into(),
                content_box.into(),
            ],
            dir,
        )
        .width(Length::Fill)
        .spacing(0)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill);

    let close_btn = button(
        text(ICON_TIMES)
            .font(NERD_FONT_MONO)
            .size(16)
    )
    .on_press(Message::CloseSettings)
    .padding(6)
    .style(|_theme: &iced::Theme, status: iced::widget::button::Status| {
        let is_hovered = status == iced::widget::button::Status::Hovered || status == iced::widget::button::Status::Pressed;
        iced::widget::button::Style {
            background: if is_hovered { Some(iced::Background::Color(theme::surface0())) } else { None },
            text_color: if is_hovered { theme::accent() } else { theme::text() },
            border: iced::Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });

    let dialog_content = column![
        row_dir(
            vec![
                text(bidi_text(s.app_settings))
                    .size(20)
                    .font(ui_font_for_bold(s.app_settings))
                    .shaping(shaping_for(s.app_settings))
                    .color(theme::accent())
                    .into(),
                Space::with_width(Length::Fill).into(),
                close_btn.into(),
            ],
            dir,
        )
        .align_y(Alignment::Center),
        Space::with_height(16),
        body,
        Space::with_height(20),
        buttons,
    ]
    .height(Length::Fill);

    container(
        container(dialog_content)
            .width(860)
            .height(Length::Fill)
            .max_height(560)
            .padding(24)
            .style(|_| iced::widget::container::Style {
                background: Some(iced::Background::Color(theme::mantle())),
                border: iced::Border {
                    color: theme::surface0(),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(|_| iced::widget::container::Style {
        background: Some(iced::Background::Color(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.6))),
        ..Default::default()
    })
    .into()
}


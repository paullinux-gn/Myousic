// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::Cell;
use std::fs;
use std::rc::Rc;

use gtk::{gdk, glib, prelude::*};
use relm4::{adw, adw::prelude::*};
use serde::{Deserialize, Serialize};

use crate::backend::utils::USER_CONFIG_PATH;
use crate::fl;

const MAX_OPACITY: u8 = 100;
const MAX_BLUR: u8 = 40;
const PRESETS: [(u8, u8); 3] = [(92, 12), (78, 30), (60, 40)];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Theme {
    #[default]
    System,
    Light,
    Dark,
    DarkAndLight,
}

impl Theme {
    const ALL: [Self; 4] = [Self::System, Self::Light, Self::Dark, Self::DarkAndLight];

    fn apply(self, window: &adw::ApplicationWindow) {
        adw::StyleManager::default().set_color_scheme(match self {
            Self::System => adw::ColorScheme::Default,
            Self::Light => adw::ColorScheme::ForceLight,
            Self::Dark | Self::DarkAndLight => adw::ColorScheme::ForceDark,
        });
        if self == Self::DarkAndLight {
            window.add_css_class("vinyl-dark-and-light");
        } else {
            window.remove_css_class("vinyl-dark-and-light");
        }
    }

    fn toggle(self) -> adw::Toggle {
        let (label, tooltip, preview_class) = match self {
            Self::System => (fl!("theme-system"), fl!("theme-system-tooltip"), "system"),
            Self::Light => (fl!("theme-light"), fl!("theme-light-tooltip"), "light"),
            Self::Dark => (fl!("theme-dark"), fl!("theme-dark-tooltip"), "dark"),
            Self::DarkAndLight => (
                fl!("theme-dark-and-light"),
                fl!("theme-dark-and-light-tooltip"),
                "dark-and-light",
            ),
        };
        let preview = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        preview.add_css_class("theme-preview");
        preview.add_css_class(preview_class);
        preview.set_halign(gtk::Align::Center);
        let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 0);
        sidebar.add_css_class("theme-preview-sidebar");
        sidebar.append(&gtk::Image::from_icon_name("audio-x-generic-symbolic"));
        let playlist = gtk::Box::new(gtk::Orientation::Vertical, 0);
        playlist.add_css_class("theme-preview-playlist");
        playlist.append(&gtk::Image::from_icon_name("view-list-symbolic"));
        preview.append(&sidebar);
        preview.append(&playlist);

        let caption = gtk::Label::new(Some(&label));
        caption.set_wrap(true);
        caption.set_max_width_chars(10);
        caption.set_justify(gtk::Justification::Center);
        let child = gtk::Box::new(gtk::Orientation::Vertical, 4);
        child.set_margin_top(4);
        child.set_margin_bottom(4);
        child.set_margin_start(5);
        child.set_margin_end(5);
        child.append(&preview);
        child.append(&caption);
        adw::Toggle::builder()
            .label(label)
            .tooltip(tooltip)
            .child(&child)
            .build()
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum PlaylistSize {
    Small,
    Mid,
    #[default]
    Large,
}

impl PlaylistSize {
    const ALL: [Self; 3] = [Self::Small, Self::Mid, Self::Large];

    fn css(self) -> String {
        let (font_scale, title, subtitle, thumbnail) = match self {
            Self::Small => (90, 9, 8, 32),
            Self::Mid => (100, 10, 9, 40),
            Self::Large => (120, 12, 11, 64),
        };
        format!(
            ".vinyl-playlist-content {{ font-size: {font_scale}%; }}
             .vinyl-playlist-content .large-title {{ font-size: {title}pt; }}
             .vinyl-playlist-content .small-title {{ font-size: {subtitle}pt; }}
             .vinyl-playlist-content .playlist-thumbnail {{ -gtk-icon-size: {thumbnail}px; }}"
        )
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
struct InterfaceSettings {
    theme: Theme,
    playlist_size: PlaylistSize,
    scroll_under_toolbar: bool,
    enabled: bool,
    opacity: u8,
    strength: u8,
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        let (opacity, strength) = PRESETS[1];
        Self {
            theme: Theme::default(),
            playlist_size: PlaylistSize::default(),
            scroll_under_toolbar: true,
            enabled: false,
            opacity,
            strength,
        }
    }
}

impl InterfaceSettings {
    fn load() -> Self {
        let mut settings: Self = fs::read_to_string(USER_CONFIG_PATH.join("interface.toml"))
            .ok()
            .and_then(|contents| toml::from_str(&contents).ok())
            .unwrap_or_default();
        settings.opacity = settings.opacity.min(MAX_OPACITY);
        settings.strength = settings.strength.min(MAX_BLUR);
        settings
    }

    fn save(self) -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(&*USER_CONFIG_PATH)?;
        let contents = toml::to_string(&self)?;
        glib::file_set_contents(USER_CONFIG_PATH.join("interface.toml"), contents.as_bytes())?;
        Ok(())
    }

    fn preset(self) -> u32 {
        if !self.enabled {
            return 0;
        }
        PRESETS
            .iter()
            .position(|pair| *pair == (self.opacity, self.strength))
            .map_or(gtk::INVALID_LIST_POSITION, |index| index as u32 + 1)
    }

    fn blur_css(self) -> String {
        if !self.enabled {
            return String::new();
        }

        let Self {
            opacity, strength, ..
        } = self;
        format!(
            "
            @media (prefers-contrast: no-preference) {{
                window.vinyl-window {{
                    background-color: transparent;
                }}
                .vinyl-start-page {{
                    background-color: var(--window-bg-color);
                }}
                /* The split view paints its own background behind the sidebar page. */
                .vinyl-split-view > .sidebar-pane,
                .vinyl-split-view > .sidebar-pane:backdrop {{
                    background-color: transparent;
                }}
                .vinyl-sidebar, .vinyl-playlist-page {{
                    backdrop-filter: blur({strength}px);
                    background-color: color-mix(in srgb, var(--sidebar-bg-color) {opacity}%, transparent);
                }}
                .vinyl-sidebar:backdrop, .vinyl-playlist-page:backdrop {{
                    background-color: color-mix(in srgb, var(--sidebar-backdrop-color) {opacity}%, transparent);
                }}
            }}
            "
        )
    }

    fn scroll_css(self, toolbar_height: i32) -> String {
        let opacity = if self.enabled {
            self.opacity.min(62)
        } else {
            62
        };
        let strength = if self.enabled {
            self.strength.min(18)
        } else {
            18
        };
        let fade_end = toolbar_height + 12;
        format!(
            ".playlist-scroll-under {{
                --vinyl-toolbar-tint: color-mix(in srgb, var(--headerbar-bg-color) {opacity}%, transparent);
            }}
            .playlist-scroll-under > .top-bar {{
                background: var(--vinyl-toolbar-tint);
                backdrop-filter: blur({strength}px);
                box-shadow: none;
            }}
            .playlist-scroll-under gridview {{
                padding-top: {toolbar_height}px;
            }}
            .playlist-scroll-under scrolledwindow > undershoot.top {{
                min-height: {fade_end}px;
                background: linear-gradient(to bottom, transparent {toolbar_height}px,
                    color-mix(in srgb, var(--vinyl-toolbar-tint) 35%, transparent) {toolbar_height}px,
                    transparent {fade_end}px);
                box-shadow: none;
            }}"
        )
    }
}

#[derive(Debug)]
pub struct Interface {
    dialog: adw::PreferencesDialog,
    provider: gtk::CssProvider,
    display: gdk::Display,
    dark_notify: Option<glib::SignalHandlerId>,
    settings: Cell<InterfaceSettings>,
    updating: Cell<bool>,
    scroll_under_toolbar: adw::SwitchRow,
    toolbar_height: Cell<i32>,
    blur: adw::SwitchRow,
    presets: adw::ToggleGroup,
    opacity: gtk::Scale,
    strength: gtk::Scale,
}

impl Interface {
    pub fn new(window: &adw::ApplicationWindow) -> Rc<Self> {
        let settings = InterfaceSettings::load();
        settings.theme.apply(window);
        let style_manager = adw::StyleManager::default();
        let sync_dark_class = glib::clone!(
            #[weak]
            window,
            move |manager: &adw::StyleManager| {
                if manager.is_dark() {
                    window.add_css_class("vinyl-dark");
                } else {
                    window.remove_css_class("vinyl-dark");
                }
            }
        );
        sync_dark_class(&style_manager);
        let dark_notify = style_manager.connect_dark_notify(sync_dark_class);

        let dialog = adw::PreferencesDialog::builder()
            .title(fl!("interface"))
            .content_width(430)
            .build();
        let page = adw::PreferencesPage::new();
        let appearance = adw::PreferencesGroup::builder()
            .title(fl!("appearance"))
            .build();
        let themes = adw::ToggleGroup::new();
        themes.set_homogeneous(true);
        for theme in Theme::ALL {
            themes.add(theme.toggle());
        }
        themes.set_active(settings.theme as u32);
        themes.set_halign(gtk::Align::Center);
        appearance.add(&themes);
        page.add(&appearance);

        let playlist = adw::PreferencesGroup::builder()
            .title(fl!("playlist-appearance"))
            .build();
        let playlist_sizes = adw::ComboRow::builder()
            .title(fl!("playlist-size"))
            .model(&gtk::StringList::new(&[
                &fl!("playlist-size-small"),
                &fl!("playlist-size-mid"),
                &fl!("playlist-size-large"),
            ]))
            .selected(settings.playlist_size as u32)
            .build();
        playlist.add(&playlist_sizes);
        let scroll_under_toolbar = adw::SwitchRow::builder()
            .title(fl!("playlist-scroll-under-toolbar"))
            .active(settings.scroll_under_toolbar)
            .build();
        adw::StyleManager::default()
            .bind_property("high-contrast", &scroll_under_toolbar, "sensitive")
            .invert_boolean()
            .sync_create()
            .build();
        playlist.add(&scroll_under_toolbar);
        page.add(&playlist);

        let group = adw::PreferencesGroup::builder()
            .title(fl!("sidebar"))
            .build();
        let blur = adw::SwitchRow::builder()
            .title(fl!("sidebar-blur"))
            .subtitle(fl!("sidebar-blur-subtitle"))
            .build();
        let presets = adw::ToggleGroup::new();
        presets.add_css_class("linked");
        for (label, tooltip) in [
            (fl!("off"), fl!("sidebar-blur-off")),
            (
                fl!("sidebar-blur-subtle"),
                fl!("sidebar-blur-subtle-tooltip"),
            ),
            (fl!("sidebar-blur-glass"), fl!("sidebar-blur-glass-tooltip")),
            (
                fl!("sidebar-blur-frosted"),
                fl!("sidebar-blur-frosted-tooltip"),
            ),
        ] {
            presets.add(adw::Toggle::builder().label(label).tooltip(tooltip).build());
        }
        presets.set_halign(gtk::Align::Center);
        presets.set_margin_top(6);
        presets.set_margin_bottom(6);
        let preset_row = adw::PreferencesRow::new();
        preset_row.set_title(&fl!("sidebar-blur-presets"));
        preset_row.set_activatable(false);
        preset_row.set_selectable(false);
        preset_row.set_child(Some(&presets));

        let (opacity_row, opacity) = slider(&fl!("sidebar-opacity"), MAX_OPACITY);
        let (strength_row, strength) = slider(&fl!("sidebar-blur-strength"), MAX_BLUR);
        group.add(&blur);
        group.add(&preset_row);
        group.add(&opacity_row);
        group.add(&strength_row);
        page.add(&group);
        dialog.add(&page);

        let display = gtk::prelude::WidgetExt::display(window);
        let provider = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let interface = Rc::new(Self {
            dialog,
            provider,
            display,
            dark_notify: Some(dark_notify),
            settings: Cell::new(settings),
            updating: Cell::new(false),
            scroll_under_toolbar,
            toolbar_height: Cell::new(46),
            blur,
            presets,
            opacity,
            strength,
        });
        interface.refresh();

        interface
            .scroll_under_toolbar
            .connect_active_notify(glib::clone!(
                #[weak]
                interface,
                move |row| interface
                    .change(|settings| settings.scroll_under_toolbar = row.is_active())
            ));
        playlist_sizes.connect_selected_notify(glib::clone!(
            #[weak]
            interface,
            move |row| {
                if let Some(&size) = PlaylistSize::ALL.get(row.selected() as usize) {
                    interface.change(|settings| settings.playlist_size = size);
                }
            }
        ));
        themes.connect_active_notify(glib::clone!(
            #[weak]
            interface,
            #[weak]
            window,
            move |group| {
                if let Some(&theme) = Theme::ALL.get(group.active() as usize) {
                    theme.apply(&window);
                    interface.change(|settings| settings.theme = theme);
                }
            }
        ));
        interface.blur.connect_active_notify(glib::clone!(
            #[weak]
            interface,
            move |row| interface.change(|settings| settings.enabled = row.is_active())
        ));
        interface.presets.connect_active_notify(glib::clone!(
            #[weak]
            interface,
            move |group| {
                let active = group.active();
                if active == gtk::INVALID_LIST_POSITION {
                    return;
                }
                interface.change(|settings| {
                    settings.enabled = active != 0;
                    if settings.enabled {
                        let (opacity, strength) = PRESETS[active as usize - 1];
                        settings.opacity = opacity;
                        settings.strength = strength;
                    }
                });
            }
        ));
        interface.opacity.connect_value_changed(glib::clone!(
            #[weak]
            interface,
            move |scale| interface
                .change(|settings| settings.opacity = scale.value().round() as u8)
        ));
        interface.strength.connect_value_changed(glib::clone!(
            #[weak]
            interface,
            move |scale| interface
                .change(|settings| settings.strength = scale.value().round() as u8)
        ));
        interface
    }

    pub fn present(&self, parent: &adw::ApplicationWindow) {
        self.dialog.present(Some(parent));
    }

    pub fn bind_playlist_toolbar(
        self: &Rc<Self>,
        toolbar: &adw::ToolbarView,
        search: &gtk::SearchBar,
        progress: &gtk::ProgressBar,
    ) {
        let row = &self.scroll_under_toolbar;
        let sync = glib::clone!(
            #[weak]
            row,
            #[weak]
            toolbar,
            #[weak]
            search,
            #[weak]
            progress,
            move || {
                let active = row.is_active()
                    && row.is_sensitive()
                    && !search.is_search_mode()
                    && !progress.is_visible();
                if active {
                    toolbar.add_css_class("playlist-scroll-under");
                } else {
                    toolbar.remove_css_class("playlist-scroll-under");
                }
                toolbar.set_extend_content_to_top_edge(active);
            }
        );
        row.connect_active_notify({
            let sync = sync.clone();
            move |_| sync()
        });
        row.connect_sensitive_notify({
            let sync = sync.clone();
            move |_| sync()
        });
        search.connect_search_mode_enabled_notify({
            let sync = sync.clone();
            move |_| sync()
        });
        progress.connect_visible_notify({
            let sync = sync.clone();
            move |_| sync()
        });
        toolbar.connect_top_bar_height_notify(glib::clone!(
            #[weak(rename_to = interface)]
            self,
            move |toolbar| {
                let height = toolbar.top_bar_height();
                if height > 0 && interface.toolbar_height.replace(height) != height {
                    interface.refresh_css();
                }
            }
        ));
        sync();
    }

    fn change(&self, update: impl FnOnce(&mut InterfaceSettings)) {
        if self.updating.get() {
            return;
        }
        let current = self.settings.get();
        let mut settings = current;
        update(&mut settings);
        if settings != current {
            self.settings.set(settings);
            self.refresh();
            if let Err(error) = settings.save() {
                log::error!("Could not save interface settings: {error}");
            }
        }
    }

    fn refresh(&self) {
        let settings = self.settings.get();
        self.updating.set(true);
        self.blur.set_active(settings.enabled);
        self.presets.set_active(settings.preset());
        self.opacity.set_value(f64::from(settings.opacity));
        self.strength.set_value(f64::from(settings.strength));
        self.opacity.set_sensitive(settings.enabled);
        self.strength.set_sensitive(settings.enabled);
        self.updating.set(false);
        self.refresh_css();
    }

    fn refresh_css(&self) {
        let settings = self.settings.get();
        let mut css = settings.playlist_size.css();
        css.push_str(&settings.blur_css());
        css.push_str(&settings.scroll_css(self.toolbar_height.get()));
        self.provider.load_from_string(&css);
    }
}

impl Drop for Interface {
    fn drop(&mut self) {
        if let Some(handler) = self.dark_notify.take() {
            adw::StyleManager::default().disconnect(handler);
        }
        gtk::style_context_remove_provider_for_display(&self.display, &self.provider);
    }
}

fn slider(title: &str, max: u8) -> (adw::ActionRow, gtk::Scale) {
    let row = adw::ActionRow::builder().title(title).build();
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, f64::from(max), 1.0);
    scale.set_draw_value(true);
    scale.set_digits(0);
    scale.set_value_pos(gtk::PositionType::Right);
    scale.set_valign(gtk::Align::Center);
    scale.set_width_request(125);
    scale.update_property(&[gtk::accessible::Property::Label(title)]);
    row.add_suffix(&scale);
    (row, scale)
}

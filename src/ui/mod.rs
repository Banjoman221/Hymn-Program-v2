pub mod main_window;
pub mod settings_window;
pub mod slide_render;
pub mod slide_window;

use crate::ui::settings_window::SettingsDraft;
use hymnos::config::{
    AppSettings, app_dir, legacy_settings_file_path, load_settings_from, path_to_slash_string,
    resolve_asset_path, settings_file_path, write_settings_to,
};
use hymnos::hymns::{SlideContent, load_hymns_from_path, load_hymns_with_fallback};
use hymnos::media::{DecodedImage, load_app_icon, load_background_with_fallback, load_image_from_path};
use hymnos::monitors::{default_monitor_name, enumerate_monitors, resolve_monitor};
use hymnos::state::CoreState;
use iced::event;
use iced::keyboard::{self, Key, key};
use iced::widget::image;
use iced::window;
use iced::{Element, Point, Size, Subscription, Task, Theme};
use std::path::PathBuf;
use tracing::warn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveMenu {
    File,
    Import,
    OtherPages,
}

#[derive(Debug, Clone)]
pub enum Message {
    MainWindowOpened(window::Id),
    SettingsWindowOpened(window::Id),
    SlideWindowOpened(window::Id),
    WindowClosed(window::Id),
    WindowResized(window::Id, Size),

    ToggleMenu(ActiveMenu),
    DismissNotice,
    ExitApp,

    SearchChanged(String),
    SelectHymn(usize),
    AddToQueue,
    RemoveFromQueue(usize),
    PlayQueueIndex(usize),
    ClearQueue,
    PrevInQueue,
    NextInQueue,
    TogglePresentation,
    ShowSpecialPage(SlideContent),

    PickCsvFile,
    CsvFilePicked(Option<PathBuf>),
    PickPowerPointFile,
    PowerPointFilePicked(Option<PathBuf>),

    OpenSettings,
    PickBackgroundImage,
    BackgroundImagePicked(Option<PathBuf>),
    SettingsMonitorChanged(String),
    SettingsDarkModeToggled(bool),
    SaveSettings { close: bool },

    EscapePressed,
}

pub struct HymnApp {
    settings_path: PathBuf,
    defaults: AppSettings,
    core: CoreState,
    background_handle: Option<image::Handle>,
    app_icon: Option<window::Icon>,

    main_window: Option<window::Id>,
    settings_window: Option<window::Id>,
    slide_window: Option<window::Id>,
    slide_size: Size,

    active_menu: Option<ActiveMenu>,
    settings_draft: Option<SettingsDraft>,
}

fn to_image_handle(img: DecodedImage) -> image::Handle {
    image::Handle::from_rgba(img.width, img.height, img.rgba)
}

fn to_window_icon(img: DecodedImage) -> Option<window::Icon> {
    window::icon::from_rgba(img.rgba, img.width, img.height).ok()
}

impl HymnApp {
    pub fn boot() -> (Self, Task<Message>) {
        let app_root = app_dir();
        let settings_path = settings_file_path();
        let legacy_path = legacy_settings_file_path(&app_root);
        let monitors = enumerate_monitors();
        let default_mon = default_monitor_name(&monitors);
        let defaults = AppSettings::defaults(&app_root, default_mon);

        let settings = load_settings_from(&settings_path, Some(&legacy_path), &app_root, &defaults);

        let csv_path = resolve_asset_path(&app_root, &settings.csv_file);
        let (hymns, csv_notice) = load_hymns_with_fallback(&csv_path);

        let bg_path = resolve_asset_path(&app_root, &settings.background);
        let (bg_img, bg_notice) = load_background_with_fallback(&bg_path);
        let background_handle = bg_img.map(to_image_handle);

        let app_icon = load_app_icon().and_then(to_window_icon);

        let mut core = CoreState::new(settings, hymns, monitors);
        core.status_notice = csv_notice.or(bg_notice);

        let (main_id, open_task) = window::open(window::Settings {
            size: Size::new(440.0, 540.0),
            resizable: false,
            icon: app_icon.clone(),
            ..window::Settings::default()
        });

        let app = Self {
            settings_path,
            defaults,
            core,
            background_handle,
            app_icon,
            main_window: Some(main_id),
            settings_window: None,
            slide_window: None,
            slide_size: Size::new(1920.0, 1080.0),
            active_menu: None,
            settings_draft: None,
        };

        (app, open_task.map(Message::MainWindowOpened))
    }

    pub fn title(&self, window_id: window::Id) -> String {
        if Some(window_id) == self.slide_window {
            "Hymn Slide V2".to_string()
        } else if Some(window_id) == self.settings_window {
            "Settings".to_string()
        } else {
            "HymnsOS".to_string()
        }
    }

    pub fn theme(&self, _window_id: window::Id) -> Theme {
        let dark = self
            .settings_draft
            .as_ref()
            .map(|d| d.settings.darkmode)
            .unwrap_or(self.core.settings.darkmode);
        if dark { Theme::Dark } else { Theme::Light }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let closes = window::close_events().map(Message::WindowClosed);
        let resizes = window::resize_events().map(|(id, size)| Message::WindowResized(id, size));
        let keys = event::listen_with(|ev, _status, _window_id| match ev {
            event::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if modifiers.command()
                    && matches!(key.as_ref(), Key::Character("q") | Key::Character("Q"))
                {
                    return Some(Message::ExitApp);
                }
                if key == Key::Named(key::Named::Escape) {
                    return Some(Message::EscapePressed);
                }
                None
            }
            _ => None,
        });

        Subscription::batch([closes, resizes, keys])
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MainWindowOpened(id) => {
                self.main_window = Some(id);
                Task::none()
            }
            Message::SettingsWindowOpened(id) => {
                self.settings_window = Some(id);
                Task::none()
            }
            Message::SlideWindowOpened(id) => {
                self.slide_window = Some(id);
                let mon = resolve_monitor(&self.core.monitors, &self.core.settings.monitor);
                Task::batch([
                    window::move_to(id, Point::new(mon.x as f32, mon.y as f32)),
                    window::set_mode(id, window::Mode::Fullscreen),
                ])
            }
            Message::WindowClosed(id) => {
                if Some(id) == self.main_window {
                    self.main_window = None;
                    return iced::exit();
                }
                if Some(id) == self.slide_window {
                    self.slide_window = None;
                    self.core.on_slide_closed();
                }
                if Some(id) == self.settings_window {
                    self.settings_window = None;
                    self.settings_draft = None;
                }
                Task::none()
            }
            Message::WindowResized(id, size) => {
                if Some(id) == self.slide_window && size.width > 0.0 && size.height > 0.0 {
                    self.slide_size = size;
                }
                Task::none()
            }
            Message::ToggleMenu(menu) => {
                self.active_menu = if self.active_menu == Some(menu) {
                    None
                } else {
                    Some(menu)
                };
                Task::none()
            }
            Message::DismissNotice => {
                self.core.status_notice = None;
                Task::none()
            }
            Message::ExitApp => iced::exit(),

            Message::SearchChanged(query) => {
                self.active_menu = None;
                self.core.set_search_query(query);
                Task::none()
            }
            Message::SelectHymn(idx) => {
                self.active_menu = None;
                self.core.select_hymn(idx);
                Task::none()
            }
            Message::AddToQueue => {
                self.active_menu = None;
                if let Err(msg) = self.core.add_to_queue() {
                    self.core.status_notice = Some(msg.to_string());
                } else {
                    self.core.status_notice = None;
                }
                Task::none()
            }
            Message::RemoveFromQueue(row) => {
                if self.core.remove_from_queue(row) {
                    return self.close_slide_window();
                }
                Task::none()
            }
            Message::PlayQueueIndex(idx) => {
                if self.core.play_queue_index(idx).is_some() {
                    return self.ensure_slide_window_open();
                }
                Task::none()
            }
            Message::ClearQueue => {
                if self.core.clear_queue() {
                    return self.close_slide_window();
                }
                Task::none()
            }
            Message::PrevInQueue => {
                if self.core.prev_in_queue().is_some() {
                    return self.ensure_slide_window_open();
                }
                Task::none()
            }
            Message::NextInQueue => {
                if self.core.next_in_queue().is_some() {
                    self.ensure_slide_window_open()
                } else {
                    self.close_slide_window()
                }
            }
            Message::TogglePresentation => {
                self.active_menu = None;
                if self.core.is_presenting() {
                    self.core.stop_presentation();
                    self.close_slide_window()
                } else {
                    match self.core.start_presentation() {
                        Ok(_) => {
                            self.core.status_notice = None;
                            self.ensure_slide_window_open()
                        }
                        Err(msg) => {
                            self.core.status_notice = Some(msg.to_string());
                            Task::none()
                        }
                    }
                }
            }
            Message::ShowSpecialPage(page) => {
                self.active_menu = None;
                self.core.show_special_page(page);
                self.ensure_slide_window_open()
            }
            Message::EscapePressed => {
                if self.slide_window.is_some() {
                    self.core.stop_presentation();
                    return self.close_slide_window();
                }
                self.active_menu = None;
                Task::none()
            }

            Message::PickCsvFile => {
                self.active_menu = None;
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Select CSV File")
                            .add_filter("CSV Files", &["csv"])
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    Message::CsvFilePicked,
                )
            }
            Message::CsvFilePicked(Some(path)) => match load_hymns_from_path(&path) {
                Ok(hymns) => {
                    let mut updated = self.core.settings.clone();
                    updated.csv_file = path_to_slash_string(&path);
                    match write_settings_to(&self.settings_path, &updated, &self.defaults) {
                        Ok(saved) => {
                            self.core.settings = saved;
                            self.core.reload_hymns(hymns);
                            self.core.status_notice = Some("Imported CSV hymn list.".to_string());
                        }
                        Err(err) => {
                            self.core.status_notice =
                                Some(format!("Loaded CSV, but failed to save settings: {err}"));
                        }
                    }
                    Task::none()
                }
                Err(err) => {
                    self.core.status_notice = Some(format!("Could not import CSV: {err}"));
                    Task::none()
                }
            },
            Message::CsvFilePicked(None) => Task::none(),

            Message::PickPowerPointFile => {
                self.active_menu = None;
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Select PowerPoint")
                            .add_filter("PowerPoint Files", &["pptx"])
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    Message::PowerPointFilePicked,
                )
            }
            Message::PowerPointFilePicked(Some(path)) => {
                if !path.is_file() {
                    self.core.status_notice =
                        Some("Selected PowerPoint file could not be found.".to_string());
                    return Task::none();
                }
                let mut updated = self.core.settings.clone();
                updated.powerpoint = path_to_slash_string(&path);
                match write_settings_to(&self.settings_path, &updated, &self.defaults) {
                    Ok(saved) => {
                        self.core.settings = saved;
                        self.core.status_notice = Some("Saved PowerPoint path.".to_string());
                    }
                    Err(err) => {
                        self.core.status_notice = Some(format!("Could not save settings: {err}"));
                    }
                }
                Task::none()
            }
            Message::PowerPointFilePicked(None) => Task::none(),

            Message::OpenSettings => {
                self.active_menu = None;
                if let Some(id) = self.settings_window {
                    return window::gain_focus(id);
                }

                self.core.monitors = enumerate_monitors();
                let mut monitor_options: Vec<String> =
                    self.core.monitors.iter().map(|m| m.name.clone()).collect();
                if !self.core.settings.monitor.is_empty()
                    && !monitor_options.contains(&self.core.settings.monitor)
                {
                    monitor_options.insert(0, self.core.settings.monitor.clone());
                }

                self.settings_draft = Some(SettingsDraft {
                    settings: self.core.settings.clone(),
                    preview_handle: self.background_handle.clone(),
                    monitor_options,
                    error_message: None,
                });

                let (id, open_task) = window::open(window::Settings {
                    size: Size::new(500.0, 420.0),
                    resizable: false,
                    icon: self.app_icon.clone(),
                    ..window::Settings::default()
                });
                self.settings_window = Some(id);
                open_task.map(Message::SettingsWindowOpened)
            }
            Message::PickBackgroundImage => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Select Image")
                        .add_filter("Image Files", &["png", "jpg", "jpeg", "bmp"])
                        .pick_file()
                        .await
                        .map(|f| f.path().to_path_buf())
                },
                Message::BackgroundImagePicked,
            ),
            Message::BackgroundImagePicked(Some(path)) => {
                if let Some(draft) = &mut self.settings_draft {
                    match load_image_from_path(&path) {
                        Ok(decoded) => {
                            draft.preview_handle = Some(to_image_handle(decoded));
                            draft.settings.background = path_to_slash_string(&path);
                            draft.error_message = None;
                        }
                        Err(err) => {
                            draft.error_message = Some(format!("Invalid image: {err}"));
                        }
                    }
                }
                Task::none()
            }
            Message::BackgroundImagePicked(None) => Task::none(),

            Message::SettingsMonitorChanged(monitor) => {
                if let Some(draft) = &mut self.settings_draft {
                    draft.settings.monitor = monitor;
                }
                Task::none()
            }
            Message::SettingsDarkModeToggled(enabled) => {
                if let Some(draft) = &mut self.settings_draft {
                    draft.settings.darkmode = enabled;
                }
                Task::none()
            }
            Message::SaveSettings { close } => {
                let Some(draft) = self.settings_draft.clone() else {
                    return Task::none();
                };
                match write_settings_to(&self.settings_path, &draft.settings, &self.defaults) {
                    Ok(saved) => {
                        self.core.settings = saved;
                        if draft.preview_handle.is_some() {
                            self.background_handle = draft.preview_handle;
                        }
                        if close {
                            if let Some(id) = self.settings_window.take() {
                                self.settings_draft = None;
                                return window::close(id);
                            }
                        } else if let Some(d) = &mut self.settings_draft {
                            d.error_message = None;
                        }
                    }
                    Err(err) => {
                        warn!("Failed saving settings: {err}");
                        if let Some(d) = &mut self.settings_draft {
                            d.error_message = Some(format!("Save failed: {err}"));
                        }
                    }
                }
                Task::none()
            }
        }
    }

    pub fn view(&self, window_id: window::Id) -> Element<'_, Message> {
        if Some(window_id) == self.slide_window {
            return slide_window::view(
                self.core.active_slide.as_ref(),
                self.background_handle.as_ref(),
                self.slide_size.width,
                self.slide_size.height,
            );
        }

        if Some(window_id) == self.settings_window
            && let Some(draft) = &self.settings_draft
        {
            return settings_window::view(draft);
        }

        main_window::view(
            &self.core,
            self.background_handle.as_ref(),
            self.active_menu,
        )
    }

    fn ensure_slide_window_open(&mut self) -> Task<Message> {
        if self.slide_window.is_some() {
            return Task::none();
        }
        self.core.monitors = enumerate_monitors();
        let mon = resolve_monitor(&self.core.monitors, &self.core.settings.monitor);
        self.slide_size = Size::new(mon.width as f32, mon.height as f32);

        let (id, open_task) = window::open(window::Settings {
            size: self.slide_size,
            position: window::Position::Specific(Point::new(mon.x as f32, mon.y as f32)),
            fullscreen: true,
            decorations: false,
            resizable: true,
            icon: self.app_icon.clone(),
            ..window::Settings::default()
        });
        self.slide_window = Some(id);
        open_task.map(Message::SlideWindowOpened)
    }

    fn close_slide_window(&mut self) -> Task<Message> {
        if let Some(id) = self.slide_window.take() {
            return window::close(id);
        }
        Task::none()
    }
}

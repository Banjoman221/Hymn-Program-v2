use crate::ui::Message;
use crate::ui::theme;
use hymnos::config::AppSettings;
use iced::alignment::Horizontal;
use iced::widget::{button, column, container, image, pick_list, row, scrollable, space, text};
use iced::{Alignment, ContentFit, Element, Fill, Font, Length, Padding};

#[derive(Debug, Clone)]
pub struct SettingsDraft {
    pub settings: AppSettings,
    pub preview_handle: Option<image::Handle>,
    pub monitor_options: Vec<String>,
    pub monitor_resolution_hint: String,
    pub error_message: Option<String>,
}

pub fn view<'a>(draft: &'a SettingsDraft) -> Element<'a, Message> {
    let header = container(
        column![
            text("Settings")
                .size(18)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::TEXT_PRIMARY),
            text("Configure stage background, projection display, and hymnbook")
                .size(12)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(2),
    )
    .width(Fill)
    .padding([12, 16])
    .style(theme::header_bar);

    // Card 1: Background Image
    let preview_inner: Element<'a, Message> = if let Some(handle) = &draft.preview_handle {
        image(handle.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Fill)
            .into()
    } else {
        container(text("No Preview").size(14).color(theme::TEXT_DIM))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .into()
    };

    let preview_box = container(
        container(preview_inner)
            .width(Length::Fixed(256.0))
            .height(Length::Fixed(144.0)),
    )
    .padding(4)
    .style(theme::stage_bezel(false));

    let bg_card = container(
        column![
            text("STAGE BACKGROUND")
                .size(11)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(theme::TEXT_MUTED),
            container(preview_box).width(Fill).center_x(Fill),
            text(draft.settings.background.as_str())
                .size(11)
                .color(theme::TEXT_DIM)
                .wrapping(text::Wrapping::WordOrGlyph)
                .align_x(Horizontal::Center)
                .width(Fill),
            row![
                button(text("Reset to Default").size(12))
                    .on_press(Message::ResetBackgroundToDefault)
                    .padding([6, 12])
                    .style(theme::secondary_btn),
                space::horizontal(),
                button(text("Choose Image…").size(12))
                    .on_press(Message::PickBackgroundImage)
                    .padding([6, 14])
                    .style(theme::primary_btn),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(theme::card);

    // Card 2: Projection Display
    let selected_monitor = if draft.settings.monitor.is_empty() {
        None
    } else {
        Some(draft.settings.monitor.clone())
    };

    let display_card = container(
        column![
            text("PROJECTION DISPLAY")
                .size(11)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(theme::TEXT_MUTED),
            row![
                pick_list(
                    draft.monitor_options.as_slice(),
                    selected_monitor,
                    Message::SettingsMonitorChanged,
                )
                .placeholder("Default Monitor")
                .style(theme::dark_pick_list)
                .width(Fill),
            ]
            .align_y(Alignment::Center),
            text(draft.monitor_resolution_hint.as_str())
                .size(11)
                .color(theme::TEXT_DIM),
        ]
        .spacing(8)
        .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(theme::card);

    // Card 3: Hymnbook CSV
    let csv_card = container(
        column![
            text("HYMNBOOK CSV")
                .size(11)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(theme::TEXT_MUTED),
            row![
                text(draft.settings.csv_file.as_str())
                    .size(11)
                    .color(theme::TEXT_DIM)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .width(Fill),
                button(text("Import CSV…").size(12))
                    .on_press(Message::PickCsvFile)
                    .padding([6, 12])
                    .style(theme::primary_btn),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(8)
        .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(theme::card);

    let mut body = column![bg_card, display_card, csv_card]
        .spacing(12)
        .padding(Padding::from(16))
        .width(Fill);

    if let Some(err) = &draft.error_message {
        body = body.push(
            container(text(err.as_str()).size(12))
                .width(Fill)
                .padding([6, 10])
                .style(theme::error_banner),
        );
    }

    let scrollable_body = scrollable(body)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(6)
                .scroller_width(6)
                .spacing(6),
        ))
        .width(Fill)
        .height(Fill);

    let footer = container(
        row![
            space::horizontal(),
            button(text("Save").size(13))
                .on_press(Message::SaveSettings { close: false })
                .padding([7, 16])
                .style(theme::secondary_btn),
            button(text("Save & Close").size(13))
                .on_press(Message::SaveSettings { close: true })
                .padding([7, 18])
                .style(theme::primary_btn),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding([10, 16])
    .style(theme::header_bar);

    container(column![header, scrollable_body, footer].width(Fill).height(Fill))
        .width(Fill)
        .height(Fill)
        .into()
}

use crate::ui::Message;
use hymnos::config::AppSettings;
use iced::alignment::Horizontal;
use iced::widget::{button, checkbox, column, container, image, pick_list, row, space, text};
use iced::{Alignment, ContentFit, Element, Fill, Length, Padding};

#[derive(Debug, Clone)]
pub struct SettingsDraft {
    pub settings: AppSettings,
    pub preview_handle: Option<image::Handle>,
    pub monitor_options: Vec<String>,
    pub error_message: Option<String>,
}

pub fn view<'a>(draft: &'a SettingsDraft) -> Element<'a, Message> {
    let preview_inner: Element<'a, Message> = if let Some(handle) = &draft.preview_handle {
        image(handle.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Fill)
            .into()
    } else {
        container(text("No Preview").size(16))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .into()
    };

    let preview_box = container(preview_inner)
        .width(Length::Fixed(300.0))
        .height(Length::Fixed(180.0))
        .style(container::bordered_box);

    let bg_path = text(draft.settings.background.as_str())
        .size(12)
        .wrapping(text::Wrapping::WordOrGlyph)
        .align_x(Horizontal::Center);

    let upload_row = row![
        space::horizontal(),
        button(text("Upload New Background").size(13))
            .on_press(Message::PickBackgroundImage)
            .padding([6, 12])
            .style(button::secondary),
    ];

    let selected_monitor = if draft.settings.monitor.is_empty() {
        None
    } else {
        Some(draft.settings.monitor.clone())
    };

    let controls_row = row![
        text("Monitors:").size(13),
        pick_list(
            draft.monitor_options.as_slice(),
            selected_monitor,
            Message::SettingsMonitorChanged,
        )
        .placeholder("Default Monitor")
        .width(Length::Fixed(190.0)),
        space::horizontal(),
        checkbox(draft.settings.darkmode)
            .label("Dark Mode")
            .on_toggle(Message::SettingsDarkModeToggled),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let action_row = row![
        button(text("Save").size(13))
            .on_press(Message::SaveSettings { close: false })
            .padding([6, 16])
            .style(button::primary),
        space::horizontal(),
        button(text("Save and Exit").size(13))
            .on_press(Message::SaveSettings { close: true })
            .padding([6, 16])
            .style(button::success),
    ]
    .align_y(Alignment::Center);

    let mut content = column![
        container(preview_box).width(Fill).center_x(Fill),
        container(bg_path).width(Fill).center_x(Fill),
        upload_row,
        controls_row,
    ]
    .spacing(12)
    .width(Fill)
    .height(Fill);

    if let Some(err) = &draft.error_message {
        content = content.push(
            container(text(err.as_str()).size(12))
                .width(Fill)
                .padding([6, 8])
                .style(container::bordered_box),
        );
    }

    content = content.push(space::vertical()).push(action_row);

    container(content)
        .width(Fill)
        .height(Fill)
        .padding(Padding::from(16))
        .into()
}

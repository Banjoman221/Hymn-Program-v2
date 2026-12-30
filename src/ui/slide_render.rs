use crate::ui::theme;
use hymnos::hymns::SlideContent;
use hymnos::state::slide_typography;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, image, stack, text};
use iced::{Color, ContentFit, Element, Fill, Font, Length, Padding};

pub const DISPLAY_FONT: Font = Font::with_name("Algerian");

/// Render a hymn slide (shared between the 16:9 live preview and the fullscreen output window).
pub fn render_slide<'a, Message: 'a>(
    slide: Option<&'a SlideContent>,
    background: Option<&'a image::Handle>,
    width: f32,
    height: f32,
    empty_label: &'a str,
) -> Element<'a, Message> {
    let Some(content) = slide else {
        return container(
            text(empty_label)
                .size(16.0)
                .color(theme::TEXT_DIM)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .center_x(Length::Fixed(width))
        .center_y(Length::Fixed(height))
        .style(|_| container::Style {
            background: Some(theme::STAGE_MATTE.into()),
            ..Default::default()
        })
        .into();
    };

    let typo = slide_typography(&content.title, width);

    let bg_layer: Element<'a, Message> = if let Some(handle) = background {
        image(handle.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Fill)
            .into()
    } else {
        container(text(""))
            .width(Fill)
            .height(Fill)
            .style(|_theme| container::Style {
                background: Some(Color::from_rgb(0.95, 0.94, 0.90).into()),
                ..Default::default()
            })
            .into()
    };

    let title_widget = text(content.title.as_str())
        .font(DISPLAY_FONT)
        .size(typo.title_size)
        .color(Color::BLACK)
        .wrapping(text::Wrapping::WordOrGlyph)
        .align_x(Horizontal::Center);

    let number_widget = text(content.label.as_str())
        .font(DISPLAY_FONT)
        .size(typo.number_size)
        .color(Color::BLACK)
        .align_x(Horizontal::Center);

    let overlay = container(
        column![
            container(title_widget)
                .padding(Padding {
                    top: typo.top_margin,
                    right: (width * 0.03).max(4.0),
                    bottom: 0.0,
                    left: (width * 0.03).max(4.0),
                })
                .center_x(Fill),
            container(number_widget).center_x(Fill),
        ]
        .align_x(Horizontal::Center)
        .spacing(0),
    )
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill);

    container(stack![bg_layer, overlay])
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .clip(true)
        .into()
}

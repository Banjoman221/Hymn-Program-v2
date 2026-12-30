use crate::ui::Message;
use crate::ui::slide_render::render_slide;
use hymnos::hymns::SlideContent;
use iced::widget::{container, image};
use iced::{Element, Fill};

pub fn view<'a>(
    slide: Option<&'a SlideContent>,
    background: Option<&'a image::Handle>,
    width: f32,
    height: f32,
) -> Element<'a, Message> {
    container(render_slide(slide, background, width, height, ""))
        .width(Fill)
        .height(Fill)
        .into()
}

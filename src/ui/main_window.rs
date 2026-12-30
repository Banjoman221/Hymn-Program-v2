use crate::ui::slide_render::render_slide;
use crate::ui::{ActiveMenu, Message};
use hymnos::hymns::SlideContent;
use hymnos::state::CoreState;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    button, column, container, image, mouse_area, row, scrollable, space, text, text_input,
};
use iced::{Alignment, Element, Fill, Length, Padding};

pub const PREVIEW_WIDTH: f32 = 320.0;
pub const PREVIEW_HEIGHT: f32 = 180.0;

pub fn view<'a>(
    state: &'a CoreState,
    background: Option<&'a image::Handle>,
    active_menu: Option<ActiveMenu>,
) -> Element<'a, Message> {
    let menu_bar = build_menu_bar(active_menu);

    let preview = container(render_slide(
        state.preview.as_ref(),
        background,
        PREVIEW_WIDTH,
        PREVIEW_HEIGHT,
        "No Preview",
    ))
    .width(Fill)
    .center_x(Fill);

    let mut search_row = row![
        text_input("Enter Page Number or Name of Hymn:", &state.search_query)
            .on_input(Message::SearchChanged)
            .on_submit(Message::TogglePresentation)
            .padding(6)
            .width(Fill),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if !state.search_query.is_empty() {
        search_row = search_row.push(
            button(text("×").size(14))
                .on_press(Message::SearchChanged(String::new()))
                .padding([5, 8])
                .style(button::subtle),
        );
    }

    let start_stop_label = if state.is_presenting() {
        "Stop"
    } else {
        "Start"
    };
    let start_stop_style = if state.is_presenting() {
        button::danger
    } else {
        button::primary
    };

    search_row = search_row
        .push(
            button(text("Add").size(13).align_x(Horizontal::Center))
                .on_press(Message::AddToQueue)
                .width(Length::Fixed(52.0))
                .padding([6, 8])
                .style(button::secondary),
        )
        .push(
            button(text(start_stop_label).size(13).align_x(Horizontal::Center))
                .on_press(Message::TogglePresentation)
                .width(Length::Fixed(54.0))
                .padding([6, 8])
                .style(start_stop_style),
        );

    // Filtered hymn list
    let hymn_rows = state.filtered_indices.iter().fold(
        column![].spacing(2).width(Fill),
        |col, &hymn_idx| {
            let Some(hymn) = state.hymns.get(hymn_idx) else {
                return col;
            };
            let is_selected = state.selected_hymn_index == Some(hymn_idx);
            let style = if is_selected {
                button::primary
            } else {
                button::text
            };
            col.push(
                button(
                    text(hymn.display())
                        .size(13)
                        .wrapping(text::Wrapping::None),
                )
                .on_press(Message::SelectHymn(hymn_idx))
                .width(Fill)
                .padding([4, 8])
                .style(style),
            )
        },
    );

    let hymn_list = container(scrollable(hymn_rows).height(Fill))
        .width(Fill)
        .height(Fill)
        .padding(4)
        .style(container::bordered_box);

    // Queue panel
    let queue_header = row![
        text("Queue:").size(13),
        space::horizontal(),
        button(text("Clear All").size(12).align_x(Horizontal::Center))
            .on_press(Message::ClearQueue)
            .width(Length::Fixed(86.0))
            .padding([4, 8])
            .style(button::secondary),
    ]
    .align_y(Alignment::Center);

    let queue_items = if state.queue.is_empty() {
        column![
            container(text("Queue is empty").size(12))
                .padding(8)
                .width(Fill)
                .center_x(Fill)
        ]
    } else {
        state.queue.iter().enumerate().fold(
            column![].spacing(2).width(Fill),
            |col, (idx, item)| {
                let is_active = state.queue_index == Some(idx);
                let label_style = if is_active {
                    button::primary
                } else {
                    button::subtle
                };

                let item_row = row![
                    button(
                        text(item.display())
                            .size(12)
                            .wrapping(text::Wrapping::None),
                    )
                    .on_press(Message::PlayQueueIndex(idx))
                    .width(Fill)
                    .padding([3, 6])
                    .style(label_style),
                    button(text("×").size(12))
                        .on_press(Message::RemoveFromQueue(idx))
                        .padding([3, 6])
                        .style(button::text),
                ]
                .spacing(4)
                .align_y(Alignment::Center);

                let interactive = mouse_area(item_row)
                    .on_double_click(Message::RemoveFromQueue(idx))
                    .on_right_press(Message::RemoveFromQueue(idx));

                col.push(interactive)
            },
        )
    };

    let queue_box = container(scrollable(queue_items).height(Length::Fixed(78.0)))
        .width(Fill)
        .padding(3)
        .style(container::bordered_box);

    let queue_nav = row![
        button(text("< Prev").size(12).align_x(Horizontal::Center))
            .on_press(Message::PrevInQueue)
            .width(Length::Fixed(66.0))
            .padding([4, 8])
            .style(button::secondary),
        space::horizontal(),
        button(text("Next >").size(12).align_x(Horizontal::Center))
            .on_press(Message::NextInQueue)
            .width(Length::Fixed(66.0))
            .padding([4, 8])
            .style(button::secondary),
    ]
    .align_y(Alignment::Center);

    let mut body = column![menu_bar].spacing(6).width(Fill).height(Fill);

    if let Some(notice) = &state.status_notice {
        body = body.push(
            container(
                row![
                    text(notice.as_str()).size(12).width(Fill),
                    button(text("×").size(12))
                        .on_press(Message::DismissNotice)
                        .padding([2, 6])
                        .style(button::text),
                ]
                .align_y(Alignment::Center)
                .spacing(6),
            )
            .width(Fill)
            .padding([4, 8])
            .style(container::bordered_box),
        );
    }

    let main_content = column![
        preview,
        search_row,
        hymn_list,
        queue_header,
        queue_box,
        queue_nav,
    ]
    .spacing(6)
    .padding(Padding::from([0, 10]))
    .width(Fill)
    .height(Fill);

    body = body.push(main_content).push(space::vertical().height(6));

    container(body).width(Fill).height(Fill).into()
}

fn build_menu_bar(active_menu: Option<ActiveMenu>) -> Element<'static, Message> {
    let menu_button = |label: &'static str, menu: ActiveMenu| {
        let style = if active_menu == Some(menu) {
            button::primary
        } else {
            button::text
        };
        button(text(label).size(13).align_y(Vertical::Center))
            .on_press(Message::ToggleMenu(menu))
            .padding([4, 10])
            .style(style)
    };

    let bar = container(
        row![
            menu_button("File", ActiveMenu::File),
            menu_button("Import", ActiveMenu::Import),
            menu_button("Other Pages", ActiveMenu::OtherPages),
        ]
        .spacing(4),
    )
    .width(Fill)
    .padding([2, 6])
    .style(container::bordered_box);

    let dropdown: Option<Element<'static, Message>> = match active_menu {
        Some(ActiveMenu::File) => Some(
            container(
                row![
                    button(text("Settings").size(12))
                        .on_press(Message::OpenSettings)
                        .padding([4, 10])
                        .style(button::secondary),
                    button(text("Exit (Ctrl+Q)").size(12))
                        .on_press(Message::ExitApp)
                        .padding([4, 10])
                        .style(button::danger),
                ]
                .spacing(6),
            )
            .width(Fill)
            .padding([4, 10])
            .style(container::rounded_box)
            .into(),
        ),
        Some(ActiveMenu::Import) => Some(
            container(
                row![
                    button(text("Import CSV").size(12))
                        .on_press(Message::PickCsvFile)
                        .padding([4, 10])
                        .style(button::secondary),
                    button(text("Import PowerPoint").size(12))
                        .on_press(Message::PickPowerPointFile)
                        .padding([4, 10])
                        .style(button::secondary),
                ]
                .spacing(6),
            )
            .width(Fill)
            .padding([4, 10])
            .style(container::rounded_box)
            .into(),
        ),
        Some(ActiveMenu::OtherPages) => Some(
            container(
                column![
                    row![
                        button(text("FP Top: Heaven's Jubilee").size(12))
                            .on_press(Message::ShowSpecialPage(SlideContent::fp_top_song()))
                            .padding([4, 8])
                            .style(button::secondary),
                        button(text("FP Bottom: Traveling On").size(12))
                            .on_press(Message::ShowSpecialPage(SlideContent::fp_bottom_song()))
                            .padding([4, 8])
                            .style(button::secondary),
                    ]
                    .spacing(6),
                    button(text("Back Page: I Know My Name Is There").size(12))
                        .on_press(Message::ShowSpecialPage(SlideContent::back_page()))
                        .padding([4, 8])
                        .style(button::secondary),
                ]
                .spacing(4),
            )
            .width(Fill)
            .padding([4, 10])
            .style(container::rounded_box)
            .into(),
        ),
        None => None,
    };

    match dropdown {
        Some(panel) => column![bar, panel].spacing(2).width(Fill).into(),
        None => bar.into(),
    }
}

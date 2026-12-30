use crate::ui::Message;
use crate::ui::slide_render::render_slide;
use crate::ui::theme;
use hymnos::hymns::SlideContent;
use hymnos::monitors::resolve_monitor;
use hymnos::state::CoreState;
use iced::alignment::Horizontal;
use iced::widget::{
    button, column, container, image, mouse_area, row, scrollable, space, text, text_input, tooltip,
};
use iced::{Alignment, ContentFit, Element, Fill, FillPortion, Font, Length, Padding};

pub const PREVIEW_WIDTH: f32 = 368.0;
pub const PREVIEW_HEIGHT: f32 = 207.0; // exact 16:9

pub fn view<'a>(
    state: &'a CoreState,
    background: Option<&'a image::Handle>,
    app_icon: Option<&'a image::Handle>,
    gear_icon: &'a image::Handle,
) -> Element<'a, Message> {
    let target_mon = resolve_monitor(&state.monitors, &state.settings.monitor);
    let monitor_summary = format!(
        "{} · {}×{}",
        target_mon.name, target_mon.width, target_mon.height
    );
    let is_live = state.is_presenting();

    // Top Header Bar
    let mut brand_row = row![].spacing(10).align_y(Alignment::Center);
    if let Some(icon) = app_icon {
        brand_row = brand_row.push(
            container(
                image(icon.clone())
                    .width(Length::Fixed(20.0))
                    .height(Length::Fixed(20.0))
                    .content_fit(ContentFit::Contain),
            )
            .width(Length::Fixed(30.0))
            .height(Length::Fixed(30.0))
            .center_x(Length::Fixed(30.0))
            .center_y(Length::Fixed(30.0))
            .style(theme::logo_badge),
        );
    }
    brand_row = brand_row.push(
        text("HymnOS")
            .size(16)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::TEXT_PRIMARY),
    );

    let status_pill = if is_live {
        container(text(format!("● LIVE · {}", target_mon.name)).size(11))
            .padding([3, 10])
            .style(theme::live_pill)
    } else {
        container(text(format!("● IDLE · {}", target_mon.name)).size(11))
            .padding([3, 10])
            .style(theme::muted_pill)
    };

    let settings_btn = tooltip(
        button(
            container(
                image(gear_icon.clone())
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0))
                    .content_fit(ContentFit::Contain),
            )
            .center_x(Fill)
            .center_y(Fill),
        )
        .on_press(Message::OpenSettings)
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .padding(0)
        .style(theme::icon_header_btn),
        container(text("Settings").size(12))
            .padding([4, 8])
            .style(theme::tooltip_box),
        tooltip::Position::Bottom,
    );

    let header = container(
        row![brand_row, status_pill, space::horizontal(), settings_btn]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding([10, 14])
    .style(theme::header_bar);

    // Left Column: Hymn Library Card
    let count_text = if state.search_query.trim().is_empty() {
        format!("{} hymns", state.hymns.len())
    } else {
        format!(
            "{} / {} hymns",
            state.filtered_indices.len(),
            state.hymns.len()
        )
    };

    let library_header = row![
        text("HYMN LIBRARY")
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(theme::TEXT_MUTED),
        space::horizontal(),
        container(text(count_text).size(11))
            .padding([2, 8])
            .style(theme::muted_pill),
    ]
    .align_y(Alignment::Center);

    let mut search_bar = row![
        text_input("Search by hymn number or title…", &state.search_query)
            .on_input(Message::SearchChanged)
            .on_submit(Message::TogglePresentation)
            .padding([8, 10])
            .size(13)
            .style(theme::search_input)
            .width(Fill),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if !state.search_query.is_empty() {
        search_bar = search_bar.push(
            button(text("×").size(14))
                .on_press(Message::SearchChanged(String::new()))
                .padding([7, 10])
                .style(theme::secondary_btn),
        );
    }

    let hymn_rows: Element<'a, Message> = if state.filtered_indices.is_empty() {
        container(
            text("No matching hymns")
                .size(13)
                .color(theme::TEXT_DIM)
                .align_x(Horizontal::Center),
        )
        .width(Fill)
        .padding(24)
        .center_x(Fill)
        .into()
    } else {
        state
            .filtered_indices
            .iter()
            .fold(column![].spacing(3).width(Fill), |col, &hymn_idx| {
                let Some(hymn) = state.hymns.get(hymn_idx) else {
                    return col;
                };
                let is_selected = state.selected_hymn_index == Some(hymn_idx);

                let num_pill = container(
                    text(format!("{:>3}", hymn.number))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .align_x(Horizontal::Center),
                )
                .padding([2, 6])
                .style(theme::number_badge(is_selected));

                let select_btn = button(
                    row![
                        num_pill,
                        text(hymn.title.as_str())
                            .size(13)
                            .wrapping(text::Wrapping::None),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::SelectHymn(hymn_idx))
                .width(Fill)
                .padding([6, 8])
                .style(theme::list_row_btn(is_selected));

                let add_btn = button(
                    text("+")
                        .size(14)
                        .font(Font {
                            weight: iced::font::Weight::Bold,
                            ..Font::DEFAULT
                        })
                        .align_x(Horizontal::Center),
                )
                .on_press(Message::AddHymnToQueue(hymn_idx))
                .width(Length::Fixed(28.0))
                .padding([5, 0])
                .style(theme::inline_add_btn);

                col.push(row![select_btn, add_btn].spacing(5).align_y(Alignment::Center))
            })
            .into()
    };

    let library_list = container(
        scrollable(hymn_rows)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(6)
                    .scroller_width(6)
                    .spacing(6),
            ))
            .height(Fill),
    )
    .width(Fill)
    .height(Fill)
    .padding(6)
    .style(theme::inset_list);

    let left_column = container(
        column![library_header, search_bar, library_list]
            .spacing(10)
            .width(Fill)
            .height(Fill),
    )
    .width(FillPortion(5))
    .height(Fill)
    .padding(14)
    .style(theme::card);

    // Right Column: Stage Preview + Transport + Quick Pages + Service Queue
    let preview_badge = if is_live {
        container(text("● LIVE").size(10))
            .padding([2, 8])
            .style(theme::live_pill)
    } else {
        container(text("PREVIEW").size(10))
            .padding([2, 8])
            .style(theme::preview_pill)
    };

    let stage_header = row![
        text("STAGE OUTPUT")
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(theme::TEXT_MUTED),
        preview_badge,
        space::horizontal(),
        text(monitor_summary).size(11).color(theme::TEXT_DIM),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let preview_frame = container(
        container(render_slide(
            state.preview.as_ref(),
            background,
            PREVIEW_WIDTH,
            PREVIEW_HEIGHT,
            "Select a hymn to preview",
        ))
        .padding(4)
        .style(theme::stage_bezel(is_live)),
    )
    .width(Fill)
    .center_x(Fill);

    let go_live_button = if is_live {
        button(
            text("■  Stop Projection")
                .size(14)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .align_x(Horizontal::Center),
        )
        .on_press(Message::TogglePresentation)
        .width(Fill)
        .padding([9, 14])
        .style(theme::stop_live_btn)
    } else {
        button(
            text("▶  Go Live")
                .size(14)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .align_x(Horizontal::Center),
        )
        .on_press(Message::TogglePresentation)
        .width(Fill)
        .padding([9, 14])
        .style(theme::go_live_btn)
    };

    let can_prev = state.queue_index.is_some_and(|idx| idx > 0);
    let can_next = !state.queue.is_empty();

    let prev_btn = button(text("‹ Prev").size(13).align_x(Horizontal::Center))
        .on_press_maybe(can_prev.then_some(Message::PrevInQueue))
        .width(Length::Fixed(72.0))
        .padding([9, 8])
        .style(theme::secondary_btn);

    let next_btn = button(text("Next ›").size(13).align_x(Horizontal::Center))
        .on_press_maybe(can_next.then_some(Message::NextInQueue))
        .width(Length::Fixed(72.0))
        .padding([9, 8])
        .style(theme::secondary_btn);

    let transport_row = row![prev_btn, go_live_button, next_btn]
        .spacing(8)
        .align_y(Alignment::Center);

    let quick_pages_row = row![
        text("Quick Pages:").size(11).color(theme::TEXT_DIM),
        button(text("FP Top").size(11))
            .on_press(Message::ShowSpecialPage(SlideContent::fp_top_song()))
            .padding([4, 9])
            .style(theme::secondary_btn),
        button(text("FP Bottom").size(11))
            .on_press(Message::ShowSpecialPage(SlideContent::fp_bottom_song()))
            .padding([4, 9])
            .style(theme::secondary_btn),
        button(text("Back Page").size(11))
            .on_press(Message::ShowSpecialPage(SlideContent::back_page()))
            .padding([4, 9])
            .style(theme::secondary_btn),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let stage_card = container(
        column![stage_header, preview_frame, transport_row, quick_pages_row]
            .spacing(10)
            .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(theme::card);

    // Service Queue Card
    let queue_header = row![
        text("SERVICE QUEUE")
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(theme::TEXT_MUTED),
        container(text(state.queue.len().to_string()).size(11))
            .padding([1, 7])
            .style(theme::muted_pill),
        space::horizontal(),
        button(text("Clear All").size(11))
            .on_press_maybe((!state.queue.is_empty()).then_some(Message::ClearQueue))
            .padding([4, 8])
            .style(theme::ghost_btn),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let queue_len = state.queue.len();
    let queue_items: Element<'a, Message> = if state.queue.is_empty() {
        container(
            text("Click + next to any hymn to build your service queue")
                .size(12)
                .color(theme::TEXT_DIM)
                .align_x(Horizontal::Center),
        )
        .width(Fill)
        .padding(18)
        .center_x(Fill)
        .into()
    } else {
        state
            .queue
            .iter()
            .enumerate()
            .fold(column![].spacing(4).width(Fill), |col, (idx, item)| {
                let is_active = state.queue_index == Some(idx);

                let play_btn = button(
                    row![
                        text(format!("{}.", idx + 1))
                            .size(11)
                            .font(Font::MONOSPACE)
                            .color(if is_active {
                                theme::TEXT_PRIMARY
                            } else {
                                theme::TEXT_DIM
                            }),
                        text(item.display())
                            .size(12)
                            .wrapping(text::Wrapping::None),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::PlayQueueIndex(idx))
                .width(Fill)
                .padding([5, 8])
                .style(theme::queue_row_btn(is_active));

                let up_btn = button(text("↑").size(12).align_x(Horizontal::Center))
                    .on_press_maybe((idx > 0).then_some(Message::MoveQueueUp(idx)))
                    .width(Length::Fixed(24.0))
                    .padding([4, 0])
                    .style(theme::ghost_btn);

                let down_btn = button(text("↓").size(12).align_x(Horizontal::Center))
                    .on_press_maybe((idx + 1 < queue_len).then_some(Message::MoveQueueDown(idx)))
                    .width(Length::Fixed(24.0))
                    .padding([4, 0])
                    .style(theme::ghost_btn);

                let del_btn = button(text("×").size(13).align_x(Horizontal::Center))
                    .on_press(Message::RemoveFromQueue(idx))
                    .width(Length::Fixed(24.0))
                    .padding([4, 0])
                    .style(theme::danger_ghost_btn);

                let row_widget = row![play_btn, up_btn, down_btn, del_btn]
                    .spacing(3)
                    .align_y(Alignment::Center);

                col.push(
                    mouse_area(row_widget)
                        .on_double_click(Message::RemoveFromQueue(idx))
                        .on_right_press(Message::RemoveFromQueue(idx)),
                )
            })
            .into()
    };

    let queue_list_box = container(
        scrollable(queue_items)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(6)
                    .scroller_width(6)
                    .spacing(6),
            ))
            .height(Fill),
    )
    .width(Fill)
    .height(Fill)
    .padding(6)
    .style(theme::inset_list);

    let queue_card = container(
        column![queue_header, queue_list_box]
            .spacing(8)
            .width(Fill)
            .height(Fill),
    )
    .width(Fill)
    .height(Fill)
    .padding(14)
    .style(theme::card);

    let right_column = column![stage_card, queue_card]
        .spacing(12)
        .width(FillPortion(5))
        .height(Fill);

    let mut page = column![header].width(Fill).height(Fill);

    if let Some(notice) = &state.status_notice {
        page = page.push(
            container(
                container(
                    row![
                        text(notice.as_str()).size(12).width(Fill),
                        button(text("×").size(13))
                            .on_press(Message::DismissNotice)
                            .padding([2, 6])
                            .style(theme::ghost_btn),
                    ]
                    .align_y(Alignment::Center)
                    .spacing(8),
                )
                .width(Fill)
                .padding([6, 10])
                .style(theme::notice_banner),
            )
            .padding(Padding {
                top: 10.0,
                right: 14.0,
                bottom: 0.0,
                left: 14.0,
            }),
        );
    }

    let workspace = container(row![left_column, right_column].spacing(14))
        .width(Fill)
        .height(Fill)
        .padding(14);

    page = page.push(workspace);

    container(page).width(Fill).height(Fill).into()
}

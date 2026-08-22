use iced::widget::{button, column, container, row, scrollable, text, text_input};
use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let query = state.launcher.query.clone();
    let selected = state.launcher.selected;
    let filtered = &state.launcher.filtered;
    let layout_is_grid = state.config.interface.launcher.layout == "grid";

    let input = text_input("Search", &query)
        .on_input(Message::LauncherInput)
        .on_submit(Message::LauncherEnter)
        .padding(12);

    let featured: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> = if let Some(app) = filtered.get(selected) {
        let r = column![text(&app.title).size(18), text(&app.id).size(10)]
            .spacing(2);
        container(r).padding(12).style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08).into()),
            ..Default::default()
        }).into()
    } else {
        text("No results").size(14).into()
    };

    let mut list = column![].spacing(4);
    for (i, app) in filtered.iter().enumerate().skip(if filtered.is_empty() { 0 } else { 1 }) {
        let mut btn = button(text(&app.title).size(14)).on_press(Message::LauncherEnter).padding(8);
        if i + 1 == selected {
            btn = btn.style(button::primary);
        }
        list = list.push(btn);
    }

    let list_scroll: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> = if layout_is_grid {
        let mut rows = column![].spacing(8);
        let mut cur = row![].spacing(8);
        let mut n = 0;
        for app in filtered.iter().skip(1) {
            cur = cur.push(button(text(&app.title).size(12)).on_press(Message::LauncherEnter).padding(8));
            n += 1;
            if n % 4 == 0 {
                rows = rows.push(cur);
                cur = row![].spacing(8);
            }
        }
        if n % 4 != 0 {
            rows = rows.push(cur);
        }
        scrollable(rows).into()
    } else {
        scrollable(list).into()
    };

    let pinned = {
        let mut r = row![].spacing(8);
        for app in state.launcher.apps.iter().take(8) {
            r = r.push(button(text(&app.title).size(10)).on_press(Message::LauncherEnter).padding(6));
        }
        r
    };

    let nav = row![
        button(text("↑").size(12)).on_press(Message::LauncherMove(-1)),
        button(text("↓").size(12)).on_press(Message::LauncherMove(1)),
        button(text("Esc").size(12)).on_press(Message::LauncherEsc),
        button(text("⌫").size(12)).on_press(Message::LauncherBack),
    ]
    .spacing(8);

    let content = column![input, nav, featured, list_scroll, pinned]
        .spacing(12)
        .padding(16)
        .width(600);

    container(content)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4).into()),
            ..Default::default()
        })
        .into()
}

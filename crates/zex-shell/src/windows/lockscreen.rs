use iced::widget::{column, container, text, text_input};
use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let now = chrono::Local::now();
    let time = now.format("%H:%M").to_string();
    let date = now.format("%Y-%m-%d").to_string();
    let ls = &state.lockscreen;
    let mut col = column![
        text(time).size(48),
        text(date).size(16),
    ]
    .spacing(8)
    .align_x(iced::Alignment::Center);

    if let Some(e) = &ls.error {
        col = col.push(text(e).size(14));
    }

    let mut input = text_input("Password", &ls.password)
        .on_input(Message::LockscreenInput)
        .on_submit(Message::LockscreenSubmit)
        .secure(true)
        .padding(10);

    if ls.busy {
        col = col.push(text("…").size(12));
    }

    col = col.push(input);

    container(col)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .padding(32)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.6).into()),
            ..Default::default()
        })
        .into()
}

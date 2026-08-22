use iced::widget::{column, container, row, text};

use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let pct = 75;
    let icon = text("volume_up").size(24);
    let bar = container(text(format!("{pct}%")).size(10))
        .width(200)
        .height(8)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(1.0, 1.0, 1.0, 0.2).into()),
            ..Default::default()
        });
    let col = column![row![icon].spacing(8).align_y(iced::Alignment::Center), bar]
        .spacing(8)
        .align_x(iced::Alignment::Center);
    container(col)
        .padding(12)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.8).into()),
            border: iced::Border {
                radius: 12.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

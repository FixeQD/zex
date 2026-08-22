use iced::widget::container;

use crate::app::{Message, State};

pub fn view<'a>(_state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    container(iced::widget::Space::new())
        .width(25)
        .height(25)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(1.0, 1.0, 1.0, 0.05).into()),
            border: iced::Border {
                radius: 12.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

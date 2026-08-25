use iced::Color;
use iced::widget::{column, container, row};

use crate::app::{Message, State};
use crate::font;
use crate::windows::card;

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let pct = 75;
    let icon = font::icon("volume_up")
        .size(24)
        .color(Color::from(palette.on_surface));
    let track_bg: Color = palette.secondary_container.into();
    let fill_bg: Color = palette.primary.into();
    let track = container(
        container(iced::widget::Space::new())
            .width(200.0 * pct as f32 / 100.0)
            .height(iced::Fill)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(fill_bg.into()),
                border: iced::Border {
                    radius: 8.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
    )
    .width(200)
    .height(16)
    .padding(0)
    .style(move |_: &iced::Theme| container::Style {
        background: Some(track_bg.into()),
        border: iced::Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });
    let col = column![
        row![icon].spacing(8).align_y(iced::Alignment::Center),
        track
    ]
    .spacing(8)
    .align_x(iced::Alignment::Center);
    container(col)
        .padding(10)
        .style(card::window(palette, 25.0))
        .into()
}

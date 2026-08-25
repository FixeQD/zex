use crate::app::{Message, State};
use iced::widget::{column, container, text, text_input};
use iced::{Border, Color};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let now = chrono::Local::now();
    let time = now.format("%H:%M").to_string();
    let date = now.format("%Y-%m-%d").to_string();
    let ls = &state.lockscreen;
    let mut col = column![
        text(time)
            .size(48)
            .color(Color::from(palette.on_background)),
        text(date)
            .size(16)
            .color(Color::from(palette.on_surface_variant)),
    ]
    .spacing(8)
    .align_x(iced::Alignment::Center);

    if let Some(e) = &ls.error {
        col = col.push(text(e).size(14).color(Color::from(palette.error)));
    }

    let input = container(
        text_input("Password", &ls.password)
            .on_input(Message::LockscreenInput)
            .on_submit(Message::LockscreenSubmit)
            .secure(true)
            .padding(10)
            .style(move |_: &iced::Theme, _| iced::widget::text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                icon: palette.on_surface_variant.into(),
                placeholder: {
                    let c: Color = palette.on_surface.into();
                    Color { a: 0.4, ..c }
                },
                value: palette.on_surface.into(),
                selection: {
                    let c: Color = palette.primary.into();
                    Color { a: 0.3, ..c }
                },
            }),
    )
    .width(240)
    .style(move |_: &iced::Theme| container::Style {
        background: Some(Color::from(palette.surface_container_high).into()),
        border: Border {
            radius: 15.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });

    if ls.busy {
        col = col.push(
            text("…")
                .size(12)
                .color(Color::from(palette.on_surface_variant)),
        );
    }

    col = col.push(input);

    container(col)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .padding(32)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(
                {
                    let c: Color = palette.surface.into();
                    Color { a: 0.8, ..c }
                }
                .into(),
            ),
            ..Default::default()
        })
        .into()
}

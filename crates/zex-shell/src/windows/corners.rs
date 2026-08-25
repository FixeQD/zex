use iced::widget::container;

use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let bg: iced::Color = state.palette.background.into();
    container(iced::widget::Space::new())
        .width(25)
        .height(25)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(bg.into()),
            ..Default::default()
        })
        .into()
}

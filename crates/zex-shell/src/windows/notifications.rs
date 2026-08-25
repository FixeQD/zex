use iced::Color;
use iced::widget::{column, container, text};

use crate::app::{Message, State};
use crate::windows::card;

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let muted: Color = palette.on_surface_variant.into();
    let mut col = column![].spacing(8);
    if state.config.services.notifications.dnd {
        col = col.push(text("DND enabled").size(12).color(muted));
    } else {
        col = col.push(text("No notifications").size(12).color(muted));
    }
    container(col)
        .padding(10)
        .style(card::window(palette, 20.0))
        .into()
}

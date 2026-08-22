use iced::widget::{column, container, text};

use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let mut col = column![].spacing(8);
    if state.config.services.notifications.dnd {
        col = col.push(text("DND enabled").size(12));
    } else {
        col = col.push(text("No notifications").size(12));
    }
    container(col).padding(12).into()
}

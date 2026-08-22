use iced::widget::{button, column, text};

use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let lock = button(text("Lock").size(14))
        .on_press(Message::LockRequested)
        .padding(12);
    let shutdown = button(text("Shutdown").size(14)).padding(12);
    let reboot = button(text("Reboot").size(14)).padding(12);
    column![lock, shutdown, reboot].spacing(12).into()
}

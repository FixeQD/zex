use iced::widget::{button, column, container, row, text};

use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let lock = button(text("Lock").size(14)).on_press(Message::LockRequested).padding(16);
    let logout = button(text("Logout").size(14)).on_press(Message::IpcRequest(crate::app::IpcRequest::Quit)).padding(16);
    let shutdown = button(text("Power Off").size(14)).padding(16);
    let reboot = button(text("Reboot").size(14)).padding(16);
    let sleep = button(text("Sleep").size(14)).padding(16);
    let restart = button(text("Restart Zex").size(14)).padding(16);

    let r1 = row![lock, reboot, logout].spacing(12);
    let r2 = row![sleep, shutdown, restart].spacing(12);
    let g = column![r1, r2].spacing(12);

    container(g).padding(16).center_x(iced::Fill).center_y(iced::Fill).into()
}

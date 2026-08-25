use iced::widget::{column, container, row};

use crate::app::{Message, State};
use crate::widgets::button::{ButtonConfig, ButtonShape, ButtonSize, ButtonType, material_button};
use crate::windows::card;

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let item = |label: &'static str, msg: Option<Message>| {
        material_button(
            ButtonConfig {
                button_type: ButtonType::Elevated,
                size: ButtonSize::Xl,
                shape: ButtonShape::Rounded,
                ..Default::default()
            },
            label,
            msg,
        )
    };

    let lock = item("Lock", Some(Message::LockRequested));
    let logout = item(
        "Logout",
        Some(Message::IpcRequest(crate::app::IpcRequest::Quit)),
    );
    let shutdown = item("Power Off", None);
    let reboot = item("Reboot", None);
    let sleep = item("Sleep", None);
    let restart = item("Restart Zex", None);

    let r1 = row![lock, reboot, logout].spacing(6);
    let r2 = row![sleep, shutdown, restart].spacing(6);
    let g = column![r1, r2].spacing(6);

    container(container(g).padding(4).style(card::window(palette, 25.0)))
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .into()
}

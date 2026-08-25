use iced::widget::{Row, text};
use zex_services::upower::Battery;

use crate::app::Message;
use crate::font;

pub fn status_icon(charging: bool, percent: u8) -> &'static str {
    zex_core::battery::icon_name(charging, percent)
}

pub fn view<'a>(
    batteries: &[Battery],
) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let Some(b) = batteries.iter().find(|b| b.is_present) else {
        return Row::new().into();
    };
    let pct = b.percent_u8();
    let charging = b.charging();
    Row::new()
        .spacing(4)
        .push(font::icon(status_icon(charging, pct)).size(12))
        .push(text(format!("{pct}%")).size(12))
        .into()
}

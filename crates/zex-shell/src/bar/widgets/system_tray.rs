use iced::widget::{Row, button, text};
use zex_services::tray::TrayItem;

use crate::app::Message;
use crate::font;

pub fn wifi_icon(enabled: bool, connected: bool, strength: Option<u8>) -> Option<&'static str> {
    if !enabled {
        return None;
    }
    if !connected {
        return Some("wifi_off");
    }
    Some(match strength {
        None => "wifi_off",
        Some(75..) => "wifi",
        Some(40..) => "wifi_2_bar",
        Some(1..) => "wifi_1_bar",
        Some(_) => "wifi_off",
    })
}

pub fn audio_icon(volume: f32, muted: bool) -> &'static str {
    if muted {
        "volume_off"
    } else if volume < 0.33 {
        "volume_mute"
    } else if volume < 0.67 {
        "volume_down"
    } else {
        "volume_up"
    }
}

pub fn view<'a>(
    items: &'a [TrayItem],
    volume: f32,
    muted: bool,
) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let mut row = Row::new().spacing(8);
    for it in items {
        row = row.push(
            button(text(&it.service).size(10)).on_press(Message::TrayActivate(it.service.clone())),
        );
    }
    row = row.push(font::icon(audio_icon(volume, muted)).size(12));
    row.into()
}

use iced::widget::{button, column, container, row, scrollable, slider, text};

use crate::app::{BaseWindowKind, Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let header = row![
        text("Quick Settings").size(16),
        button(text("Settings").size(10)).on_press(Message::OpenBaseWindow(BaseWindowKind::Settings)),
        button(text("Power").size(10)).on_press(Message::OpenLayerShell(crate::app::WindowKind::PowerMenu)),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let audio = column![
        text("Audio").size(12),
        slider(0..=100, 80, |_| Message::TrayActivate("audio".into())),
    ]
    .spacing(4);

    let brightness = column![
        text("Brightness").size(12),
        slider(0..=100, 60, |_| Message::TrayActivate("backlight".into())),
    ]
    .spacing(4);

    let mut notifs = column![text("Notifications").size(12)].spacing(4);
    if state.config.services.notifications.dnd {
        notifs = notifs.push(text("Do not disturb").size(10));
    } else {
        notifs = notifs.push(text("No notifications").size(10));
    }
    let notifs_scroll = scrollable(notifs).height(200);

    let clear = button(text("Clear All").size(10)).on_press(Message::TrayActivate("clear".into()));

    let content = column![header, audio, brightness, notifs_scroll, clear]
        .spacing(12)
        .padding(12)
        .width(400);

    container(content)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.1, 0.1, 0.1, 0.95).into()),
            border: iced::Border {
                radius: 16.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

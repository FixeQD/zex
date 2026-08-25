use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Border, Color};

use crate::app::{Message, State};
use crate::widgets::{
    button::{ButtonConfig, ButtonSize, ButtonType, connected_group, material_button},
    slider::{SliderConfig, material_slider},
};
use crate::windows::card;

#[allow(dead_code)]
fn slider_style(
    palette: &zex_core::theme::palette::Palette,
) -> impl Fn(&iced::Theme, iced::widget::slider::Status) -> iced::widget::slider::Style + '_ {
    use iced::widget::slider::{Handle, HandleShape, Rail, Style};
    move |_, _| Style {
        rail: Rail {
            backgrounds: (
                Color::from(palette.primary).into(),
                Color::from(palette.secondary_container).into(),
            ),
            width: 8.0,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
        },
        handle: Handle {
            shape: HandleShape::Circle { radius: 8.0 },
            background: Color::from(palette.primary).into(),
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        },
    }
}

#[allow(dead_code)]
fn toggle_button<'a>(
    label: &'static str,
    palette: &'a zex_core::theme::palette::Palette,
    active: bool,
) -> iced::widget::Button<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    button(text(label).size(11))
        .padding([6, 10])
        .style(card::item(
            palette,
            if active { 999.0 } else { 8.0 },
            active,
        ))
}

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let muted: Color = palette.on_surface_variant.into();

    let header = row![
        text("Quick Settings").size(16),
        material_button(
            ButtonConfig {
                button_type: ButtonType::Tonal,
                size: ButtonSize::Sm,
                ..Default::default()
            },
            "Settings",
            Some(Message::OpenSettings)
        ),
        material_button(
            ButtonConfig {
                button_type: ButtonType::Tonal,
                size: ButtonSize::Sm,
                ..Default::default()
            },
            "Power",
            Some(Message::OpenLayerShell(crate::app::WindowKind::PowerMenu))
        ),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let toggles = connected_group(vec![
        material_button(
            ButtonConfig {
                button_type: if true {
                    ButtonType::Filled
                } else {
                    ButtonType::Tonal
                },
                size: ButtonSize::Sm,
                ..Default::default()
            },
            "Wi-Fi",
            Some(Message::TrayActivate("wifi".into())),
        ),
        material_button(
            ButtonConfig {
                button_type: if false {
                    ButtonType::Filled
                } else {
                    ButtonType::Tonal
                },
                size: ButtonSize::Sm,
                ..Default::default()
            },
            "Bluetooth",
            Some(Message::TrayActivate("bluetooth".into())),
        ),
        material_button(
            ButtonConfig {
                button_type: if state.config.services.notifications.dnd {
                    ButtonType::Filled
                } else {
                    ButtonType::Tonal
                },
                size: ButtonSize::Sm,
                ..Default::default()
            },
            "DND",
            Some(Message::SettingsNotificationsDnd(
                !state.config.services.notifications.dnd,
            )),
        ),
    ]);

    let audio_cfg = SliderConfig {
        min: 0,
        max: 100,
        step: 1,
        show_value: true,
        continuous: false,
    };
    let audio = column![
        text("Audio").size(12).color(muted),
        material_slider(
            audio_cfg,
            80,
            |v| Message::TrayActivate(format!("audio:{v}")),
            None
        )
    ]
    .spacing(4);

    let brightness_cfg = SliderConfig {
        min: 0,
        max: 100,
        step: 1,
        show_value: true,
        continuous: false,
    };
    let brightness = column![
        text("Brightness").size(12).color(muted),
        material_slider(
            brightness_cfg,
            60,
            |v| Message::TrayActivate(format!("backlight:{v}")),
            None
        )
    ]
    .spacing(4);

    let mut notifs = column![text("Notifications").size(12).color(muted)].spacing(4);
    if state.config.services.notifications.dnd {
        notifs = notifs.push(text("Do not disturb").size(10).color(muted));
    } else {
        notifs = notifs.push(text("No notifications").size(10).color(muted));
    }
    let notifs_scroll = scrollable(notifs).height(200);

    let clear = material_button(
        ButtonConfig {
            button_type: ButtonType::Text,
            size: ButtonSize::Sm,
            shape: crate::widgets::button::ButtonShape::Rounded,
            ..Default::default()
        },
        "Clear All",
        Some(Message::TrayActivate("clear".into())),
    );

    let content = column![header, toggles, audio, brightness, notifs_scroll, clear]
        .spacing(12)
        .padding(12)
        .width(400);

    container(content)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Color::from(palette.surface_dim).into()),
            border: Border {
                color: {
                    let c: Color = palette.outline_variant.into();
                    Color { a: 0.5, ..c }
                },
                width: 1.0,
                radius: 20.0.into(),
            },
            text_color: Some(palette.on_background.into()),
            ..Default::default()
        })
        .into()
}

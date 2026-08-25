pub mod bar;
pub mod corners;
pub mod launcher;
pub mod lockscreen;
pub mod notifications;
pub mod osd;
pub mod powermenu;
pub mod quickcenter;
pub mod settings;
pub mod wallpaper;

/// Shared surface_container card style + item pill for popup windows
pub mod card {
    use iced::widget::{button, container};
    use iced::{Border, Color};
    use zex_core::theme::palette::Palette;

    pub fn window(
        palette: &Palette,
        radius: f32,
    ) -> impl Fn(&iced::Theme) -> container::Style + '_ {
        move |_| container::Style {
            background: Some(Color::from(palette.surface_container).into()),
            border: Border {
                color: {
                    let c: Color = palette.outline_variant.into();
                    Color { a: 0.5, ..c }
                },
                width: 1.0,
                radius: radius.into(),
            },
            text_color: Some(palette.on_surface.into()),
            ..Default::default()
        }
    }

    /// transparent -> hover surface_container_high -> selected primary_container
    pub fn item(
        palette: &Palette,
        radius: f32,
        selected: bool,
    ) -> impl Fn(&iced::Theme, button::Status) -> button::Style + '_ {
        move |_, status| {
            let (background, text_color) = if selected {
                (
                    palette.primary_container.into(),
                    palette.on_primary_container.into(),
                )
            } else {
                match status {
                    button::Status::Hovered | button::Status::Pressed => (
                        Color::from(palette.surface_container_high),
                        palette.on_surface.into(),
                    ),
                    _ => (Color::TRANSPARENT, Color::from(palette.on_background)),
                }
            };
            button::Style {
                background: Some(background.into()),
                text_color,
                border: Border {
                    radius: radius.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }
    }
}

use iced::window::Id as IcedId;
use iced_exwlshell::reexport::{
    Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};
use zex_core::Settings;

use crate::app::{BaseWindowKind, WindowKind};

fn thickness_for_density(density: i8) -> i32 {
    match density {
        -1 => 35,
        -2 => 30,
        -3 => 25,
        0 => 40,
        _ => 40,
    }
}

fn anchor_from_side(side: &str) -> Anchor {
    match side {
        "top" => Anchor::Top | Anchor::Left | Anchor::Right,
        "bottom" => Anchor::Bottom | Anchor::Left | Anchor::Right,
        "left" => Anchor::Left | Anchor::Top | Anchor::Bottom,
        "right" => Anchor::Right | Anchor::Top | Anchor::Bottom,
        _ => Anchor::Bottom | Anchor::Left | Anchor::Right,
    }
}

fn anchor_from_vec(v: &[zex_core::settings::Anchor]) -> Anchor {
    let mut a = Anchor::empty();
    for e in v {
        a |= match e {
            zex_core::settings::Anchor::Top => Anchor::Top,
            zex_core::settings::Anchor::Right => Anchor::Right,
            zex_core::settings::Anchor::Bottom => Anchor::Bottom,
            zex_core::settings::Anchor::Left => Anchor::Left,
        };
    }
    if a.is_empty() {
        Anchor::Bottom | Anchor::Right
    } else {
        a
    }
}

/// Factory: translate a high-level WindowKind into low-level NewLayerShellSettings
///
/// TODO: `monitor` isn't resolved to a real output/connector name, so every kind uses `OutputOption::Active` (compositor picks) regardless of the requested monitor.
/// Needs an index -> connector-name lookup to fix properly
pub fn layer_settings_for(kind: &WindowKind, cfg: &Settings) -> NewLayerShellSettings {
    match kind {
        WindowKind::Bar { monitor, bar_id } => {
            let (side, density) = if *bar_id == 1 {
                (cfg.interface.bar2.side.as_str(), cfg.interface.bar2.density)
            } else {
                (cfg.interface.bar.side.as_str(), cfg.interface.bar.density)
            };
            let thickness = thickness_for_density(density);
            // wlr-layer-shell requires an explicit size on any axis not anchored to both opposite edges 0 on the anchored-both-edges axis means fill.
            let size = if matches!(side, "left" | "right") {
                Some((thickness as u32, 0))
            } else {
                Some((0, thickness as u32))
            };
            NewLayerShellSettings {
                anchor: anchor_from_side(side),
                layer: Layer::Top,
                exclusive_zone: Some(thickness),
                size,
                margin: None,
                keyboard_interactivity: KeyboardInteractivity::None,
                output_option: OutputOption::Active,
                events_transparent: false,
                namespace: Some(if *bar_id == 0 {
                    format!("zex-bar-{}", monitor)
                } else {
                    format!("zex-bar2-{}", monitor)
                }),
            }
        }
        WindowKind::Wallpaper { monitor } => NewLayerShellSettings {
            anchor: Anchor::all(),
            layer: Layer::Background,
            exclusive_zone: None,
            size: None,
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::None,
            output_option: OutputOption::Active,
            events_transparent: true,
            namespace: Some(format!("zex-wallpaper-{}", monitor)),
        },
        WindowKind::Launcher => NewLayerShellSettings {
            anchor: Anchor::all(),
            layer: Layer::Overlay,
            exclusive_zone: None,
            size: Some((cfg.interface.launcher.width, cfg.interface.launcher.height)),
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            output_option: OutputOption::Active,
            events_transparent: false,
            namespace: Some("zex-launcher".into()),
        },
        WindowKind::QuickCenter => NewLayerShellSettings {
            anchor: Anchor::Right | Anchor::Top | Anchor::Bottom,
            layer: Layer::Overlay,
            exclusive_zone: None,
            size: Some((400, 600)),
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            output_option: OutputOption::Active,
            events_transparent: false,
            namespace: Some("zex-quickcenter".into()),
        },
        WindowKind::Osd => {
            let anchor = anchor_from_vec(&cfg.services.osd.anchor);
            NewLayerShellSettings {
                anchor,
                layer: Layer::Overlay,
                exclusive_zone: None,
                size: Some((300, 80)),
                margin: Some((10, 10, 10, 10)),
                keyboard_interactivity: KeyboardInteractivity::None,
                output_option: OutputOption::Active,
                events_transparent: false,
                namespace: Some("zex-osd".into()),
            }
        }
        WindowKind::PowerMenu => NewLayerShellSettings {
            anchor: Anchor::all(),
            layer: Layer::Overlay,
            exclusive_zone: None,
            size: Some((400, 300)),
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            output_option: OutputOption::Active,
            events_transparent: false,
            namespace: Some("zex-powermenu".into()),
        },
        WindowKind::Notification { monitor } => {
            let anchor = anchor_from_vec(&cfg.interface.notifications.anchor);
            NewLayerShellSettings {
                anchor,
                layer: Layer::Overlay,
                exclusive_zone: None,
                size: None,
                margin: Some((10, 10, 10, 10)),
                keyboard_interactivity: KeyboardInteractivity::None,
                output_option: OutputOption::Active,
                events_transparent: false,
                namespace: Some(format!("zex-notifications-{}", monitor)),
            }
        }
        WindowKind::Corner { name } => {
            let anchor = match name.as_str() {
                "top-left" => Anchor::Top | Anchor::Left,
                "top-right" => Anchor::Top | Anchor::Right,
                "bottom-left" => Anchor::Bottom | Anchor::Left,
                "bottom-right" => Anchor::Bottom | Anchor::Right,
                _ => Anchor::Top | Anchor::Left,
            };
            NewLayerShellSettings {
                anchor,
                layer: Layer::Top,
                exclusive_zone: None,
                size: Some((25, 25)),
                margin: None,
                keyboard_interactivity: KeyboardInteractivity::None,
                output_option: OutputOption::Active,
                events_transparent: true,
                namespace: Some(format!("zex-corner-{}", name)),
            }
        }
        WindowKind::Lockscreen { monitor } => NewLayerShellSettings {
            anchor: Anchor::all(),
            layer: Layer::Overlay,
            exclusive_zone: None,
            size: None,
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            output_option: OutputOption::Active,
            events_transparent: false,
            namespace: Some(format!("zex-lockscreen-{}", monitor)),
        },
        WindowKind::Settings => NewLayerShellSettings {
            anchor: Anchor::all(),
            layer: Layer::Overlay,
            exclusive_zone: None,
            size: Some((700, 550)),
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            output_option: OutputOption::Active,
            events_transparent: false,
            namespace: Some("zex-settings".into()),
        },
    }
}

pub fn base_settings_for(kind: &BaseWindowKind) -> iced_exwlshell::actions::IcedXdgWindowSettings {
    match kind {
        BaseWindowKind::Settings => iced_exwlshell::actions::IcedXdgWindowSettings {
            size: None,
            client_side_decorations: true,
        },
    }
}

pub fn create_layer_shell(kind: WindowKind, cfg: &Settings, id: IcedId) -> crate::app::Message {
    let settings = layer_settings_for(&kind, cfg);
    crate::app::Message::NewLayerShell(settings, id)
}

pub fn create_base_window(kind: BaseWindowKind, id: IcedId) -> crate::app::Message {
    let settings = base_settings_for(&kind);
    crate::app::Message::NewBaseWindow(settings, id)
}

pub fn create_session_lock(_id: IcedId) -> crate::app::Message {
    crate::app::Message::DoLock
}

pub fn close_window_action(id: IcedId) -> crate::app::Message {
    crate::app::Message::RemoveWindow(id)
}

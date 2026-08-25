use crate::app::{Message, State};
use crate::widgets::navigation_rail::{RailConfig, RailItem, material_navigation_rail};
use crate::windows::card;
use iced::widget::{button, column, container, row, scrollable, text};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let palette = &state.palette;
    let rail_selected = match state.settings.active_tab {
        crate::app::Tab::Quick => RailItem::Home,
        crate::app::Tab::Appearance => RailItem::Settings,
        crate::app::Tab::Interface => RailItem::Settings,
        crate::app::Tab::Services => RailItem::Notifications,
        crate::app::Tab::Network => RailItem::Notifications,
        crate::app::Tab::Bluetooth => RailItem::Notifications,
        crate::app::Tab::About => RailItem::Apps,
    };
    let rail = material_navigation_rail(
        RailConfig {
            selected: rail_selected,
            extended: false,
            show_labels: false,
        },
        |item| {
            let tab = match item {
                RailItem::Home => crate::app::Tab::Quick,
                RailItem::Settings => crate::app::Tab::Appearance,
                RailItem::Notifications => crate::app::Tab::Services,
                RailItem::Apps => crate::app::Tab::About,
            };
            Message::SettingsTab(tab)
        },
    );
    let tabs = [
        ("Quick", crate::app::Tab::Quick),
        ("Appearance", crate::app::Tab::Appearance),
        ("Interface", crate::app::Tab::Interface),
        ("Services", crate::app::Tab::Services),
        ("Network", crate::app::Tab::Network),
        ("Bluetooth", crate::app::Tab::Bluetooth),
        ("About", crate::app::Tab::About),
    ];
    let mut tabs_row = row![].spacing(4);
    for (label, tab) in tabs {
        let selected = state.settings.active_tab == tab;
        tabs_row = tabs_row.push(
            button(text(label).size(12))
                .on_press(Message::SettingsTab(tab))
                .padding(8)
                .style(card::item(palette, 15.0, selected)),
        );
    }
    let content: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> =
        match state.settings.active_tab {
            crate::app::Tab::Quick => column![
                text("Quick").size(16),
                text(state.config.appearance.wallcolors.wallpaper_path.clone()).size(12)
            ]
            .spacing(8)
            .padding(12)
            .into(),
            crate::app::Tab::Appearance => column![text("Appearance").size(16)]
                .spacing(8)
                .padding(12)
                .into(),
            crate::app::Tab::Interface => column![text("Interface").size(16)]
                .spacing(8)
                .padding(12)
                .into(),
            crate::app::Tab::Services => column![text("Services").size(16)]
                .spacing(8)
                .padding(12)
                .into(),
            crate::app::Tab::Network => {
                let mut col = column![text("Network").size(16)].spacing(8);
                col = col.push(
                    row![
                        button(text("Scan").size(10))
                            .on_press(Message::NetworkScan)
                            .padding(6),
                        text("NetworkManager + iwd via zbus").size(10)
                    ]
                    .spacing(8),
                );
                if let Some(snap) = &state.network_nm {
                    col = col.push(
                        text(format!(
                            "NM: Wi-Fi {} | Ethernet {}",
                            if snap.wifi_enabled { "on" } else { "off" },
                            if snap.ethernet.connected {
                                "connected"
                            } else {
                                "off"
                            }
                        ))
                        .size(10),
                    );
                    for ap in snap.access_points.iter().take(10) {
                        col = col.push(
                            row![
                                text(&ap.ssid).size(10),
                                text(format!("{}%", ap.strength)).size(10),
                                text(if ap.secured { "🔒" } else { "" }).size(10)
                            ]
                            .spacing(8),
                        );
                    }
                } else {
                    col = col.push(text("NM: unavailable").size(10));
                }
                if let Some(snap) = &state.network_iwd {
                    col = col.push(
                        text(format!(
                            "iwd: {} {} {}",
                            snap.interface,
                            snap.state,
                            if snap.scanning { "scanning" } else { "" }
                        ))
                        .size(10),
                    );
                    for ap in snap.networks.iter().take(10) {
                        col = col.push(
                            row![
                                text(&ap.ssid).size(10),
                                text(format!("{}dBm", ap.signal_dbm)).size(10)
                            ]
                            .spacing(8),
                        );
                    }
                } else {
                    col = col.push(text("iwd: unavailable").size(10));
                }
                scrollable(col.padding(12)).into()
            }
            crate::app::Tab::Bluetooth => {
                let mut col = column![text("Bluetooth").size(16)].spacing(8);
                col = col.push(
                    button(text("Scan").size(10))
                        .on_press(Message::BluetoothScan)
                        .padding(6),
                );
                if let Some(snap) = &state.bluetooth {
                    col = col.push(
                        text(format!(
                            "{} devices, powered: {}",
                            snap.devices.len(),
                            snap.powered
                        ))
                        .size(10),
                    );
                    for d in snap.devices.iter().take(10) {
                        col = col.push(
                            row![
                                text(&d.alias).size(10),
                                text(if d.connected { "●" } else { "○" }).size(10)
                            ]
                            .spacing(8),
                        );
                    }
                } else {
                    col = col.push(text("No data - press Scan").size(10));
                }
                scrollable(col.padding(12)).into()
            }
            crate::app::Tab::About => column![
                text("Zex Shell").size(18),
                text(env!("CARGO_PKG_VERSION")).size(12)
            ]
            .spacing(8)
            .padding(12)
            .into(),
        };
    let col = column![tabs_row, scrollable(content).height(400)]
        .spacing(12)
        .padding(12)
        .width(630);
    let content_row = row![rail, col].spacing(8).align_y(iced::Alignment::Start);
    container(content_row)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .padding(8)
        .width(700)
        .height(550)
        .style(card::window(palette, 20.0))
        .into()
}

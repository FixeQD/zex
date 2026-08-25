use iced::widget::{Row, button, text};
use iced::{Border, Color};
use zex_core::theme::palette::Palette;
use zex_services::compositor::{WindowInfo, WorkspaceInfo};

use crate::app::Message;

pub fn page_window(active: i32, amount: usize) -> (i32, i32) {
    let amount = amount.max(1) as i32;
    let base = (active - 1).div_euclid(amount) * amount + 1;
    (base, base + amount - 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Numbers,
    Dots,
    Windows,
}

impl Style {
    pub fn from_settings(s: &str) -> Self {
        match s {
            "dots" => Self::Dots,
            "windows" => Self::Windows,
            _ => Self::Numbers,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub style: Style,
    pub fixed: bool,
    pub amount: usize,
    pub vertical: bool,
    pub display_offset: i32,
}

/// Workspace pill: transparent -> hover surface_container_highest -> active primary/on_primary.
fn pill(
    palette: &Palette,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style + '_ {
    move |_, status| {
        let (background, text_color) = if active {
            (
                Color::from(palette.primary),
                Color::from(palette.on_primary),
            )
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => (
                    Color::from(palette.surface_container_highest),
                    Color::from(palette.on_background),
                ),
                _ => (Color::TRANSPARENT, Color::from(palette.on_background)),
            }
        };
        button::Style {
            background: Some(background.into()),
            text_color,
            border: Border {
                radius: 20.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn view<'a>(
    workspaces: &[WorkspaceInfo],
    windows: &[WindowInfo],
    opts: Options,
    palette: &'a Palette,
) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let mut real: Vec<i32> = workspaces.iter().map(|w| w.id).collect();
    real.sort_unstable();
    real.dedup();
    let active = workspaces
        .iter()
        .find(|w| w.active)
        .map(|w| w.id)
        .unwrap_or(-1);
    let (from, to) = if opts.fixed {
        page_window(active, opts.amount)
    } else if real.is_empty() {
        (1, 1)
    } else {
        (*real.first().unwrap(), *real.last().unwrap())
    };
    fn label(style: Style, windows: &[WindowInfo], id: i32) -> String {
        match style {
            Style::Numbers => id.to_string(),
            Style::Dots => "•".to_string(),
            Style::Windows => {
                let names: Vec<String> = windows
                    .iter()
                    .filter(|w| w.workspace == id)
                    .map(|w| w.class.clone())
                    .collect();
                if names.is_empty() {
                    "○".to_string()
                } else {
                    names.join(" ")
                }
            }
        }
    }

    if opts.vertical {
        let mut col = iced::widget::Column::new().spacing(4);
        for id in from..=to {
            let is_active = id == active;
            let raw = id - opts.display_offset;
            let padding: [u16; 2] = if opts.style == Style::Dots {
                [2, 2]
            } else {
                [10, 4]
            };
            let btn = button(
                text(label(opts.style, windows, id)).size(if opts.style == Style::Dots {
                    10
                } else {
                    12
                }),
            )
            .on_press(Message::SwitchWorkspace(raw))
            .padding(padding)
            .style(pill(palette, is_active));
            col = col.push(btn);
        }
        col.into()
    } else {
        let mut row = Row::new().spacing(4);
        for id in from..=to {
            let is_active = id == active;
            let raw = id - opts.display_offset;
            let padding: [u16; 2] = if opts.style == Style::Dots {
                [2, 2]
            } else {
                [4, 10]
            };
            let btn = button(
                text(label(opts.style, windows, id)).size(if opts.style == Style::Dots {
                    10
                } else {
                    12
                }),
            )
            .on_press(Message::SwitchWorkspace(raw))
            .padding(padding)
            .style(pill(palette, is_active));
            row = row.push(btn);
        }
        row.into()
    }
}

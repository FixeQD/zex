use crate::app::{LauncherMode, Message, State};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use zex_core::theme::palette::Palette;

// M3 surface_container color scale via State::palette, radii/spacing per selement below.
mod style {
    use super::Palette;
    use iced::widget::{button, container, text_input};
    use iced::{Border, Color};

    fn with_alpha(c: Color, a: f32) -> Color {
        Color { a, ..c }
    }

    /// Launcher card: surface_container bg, outline_variant border @ 50%, 20px radius.
    pub fn window(palette: &Palette) -> impl Fn(&iced::Theme) -> container::Style + '_ {
        move |_| container::Style {
            background: Some(Color::from(palette.surface_container).into()),
            border: Border {
                color: with_alpha(palette.outline_variant.into(), 0.5),
                width: 1.0,
                radius: 20.0.into(),
            },
            text_color: Some(palette.on_surface.into()),
            ..Default::default()
        }
    }

    /// surface_container_high bg, 15px radius.
    pub fn search_bar(palette: &Palette) -> impl Fn(&iced::Theme) -> container::Style + '_ {
        move |_| container::Style {
            background: Some(Color::from(palette.surface_container_high).into()),
            border: Border {
                radius: 15.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    pub fn search_input(
        palette: &Palette,
    ) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style + '_ {
        move |_, _| text_input::Style {
            background: Color::TRANSPARENT.into(),
            border: Border::default(),
            icon: palette.on_surface_variant.into(),
            placeholder: with_alpha(palette.on_surface.into(), 0.4),
            value: palette.on_surface.into(),
            selection: with_alpha(palette.primary.into(), 0.3),
        }
    }

    /// Mode tab / pinned pill: transparent -> hover surface_container_high -> selected primary_container.
    pub fn tab(
        palette: &Palette,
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
                    _ => (
                        Color::TRANSPARENT,
                        with_alpha(palette.on_surface.into(), 0.7),
                    ),
                }
            };
            button::Style {
                background: Some(background.into()),
                text_color,
                border: Border {
                    radius: 15.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }
    }

    /// List item row: 6px radius, transparent -> hover/selected surface_container_high/_highest.
    pub fn item(
        palette: &Palette,
        selected: bool,
    ) -> impl Fn(&iced::Theme, button::Status) -> button::Style + '_ {
        move |_, status| {
            let background = if selected {
                Color::from(palette.surface_container_highest)
            } else {
                match status {
                    button::Status::Hovered | button::Status::Pressed => {
                        palette.surface_container_high.into()
                    }
                    _ => Color::TRANSPARENT,
                }
            };
            button::Style {
                background: Some(background.into()),
                text_color: palette.on_surface.into(),
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }
    }

    /// Featured/preview card for the top search result.
    pub fn featured(palette: &Palette) -> impl Fn(&iced::Theme) -> container::Style + '_ {
        move |_| container::Style {
            background: Some(Color::from(palette.surface_container_high).into()),
            border: Border {
                radius: 12.0.into(),
                ..Default::default()
            },
            text_color: Some(palette.on_surface.into()),
            ..Default::default()
        }
    }

    pub fn muted(palette: &Palette) -> Color {
        with_alpha(palette.on_surface.into(), 0.4)
    }
}

fn mode_tabs<'a>(
    mode: LauncherMode,
    palette: &'a Palette,
) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let modes = [
        (LauncherMode::Combined, "All"),
        (LauncherMode::Emojis, "Emoji"),
        (LauncherMode::Clipboard, "Clip"),
        (LauncherMode::Theme, "Theme"),
        (LauncherMode::Calculator, "Calc"),
        (LauncherMode::Windows, "Win"),
        (LauncherMode::Actions, "Act"),
        (LauncherMode::Ai, "AI"),
    ];
    let mut r = row![].spacing(4);
    for (m, label) in modes {
        r = r.push(
            button(text(label).size(10))
                .on_press(Message::LauncherMode(m))
                .padding([4, 10])
                .style(style::tab(palette, m == mode)),
        );
    }
    r.into()
}

fn breadcrumb<'a>(
    submenu: &'a [String],
    palette: &'a Palette,
) -> Option<iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer>> {
    if submenu.is_empty() {
        return None;
    }
    let mut r = row![
        button(text("‹ Back").size(10))
            .on_press(Message::LauncherSubmenuPop)
            .style(style::tab(palette, false))
    ]
    .spacing(8);
    for s in submenu {
        r = r.push(text(s).size(10).color(style::muted(palette)));
    }
    Some(r.into())
}

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let selected = state.launcher.selected;
    let mode = state.launcher.mode;
    let palette = &state.palette;

    let input = container(
        text_input("Search", &state.launcher.query)
            .on_input(Message::LauncherInput)
            .on_submit(Message::LauncherEnter)
            .padding(10)
            .style(style::search_input(palette)),
    )
    .style(style::search_bar(palette));

    let tabs = mode_tabs(mode, palette);

    let bc = breadcrumb(&state.launcher.submenu, palette);

    let content: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> = match mode {
        LauncherMode::Emojis => {
            let lower = state.launcher.query.to_lowercase();
            let query = state.launcher.query.clone();
            let cols = state.config.interface.launcher.grid_columns as usize;
            let limit = state.config.interface.launcher.emoji_limit;
            let emojis: Vec<String> = emojis::iter()
                .filter(|e| {
                    lower.is_empty() || e.name().contains(&lower) || e.as_str().contains(&query)
                })
                .take(limit)
                .map(|e| e.as_str().to_string())
                .collect();
            let mut grid = column![].spacing(8);
            let mut cur = row![].spacing(8);
            for (i, e) in emojis.iter().enumerate() {
                cur = cur.push(
                    button(text(e.clone()).size(18))
                        .on_press(Message::LauncherInput(e.clone()))
                        .padding(8)
                        .style(style::item(palette, i == selected)),
                );
                if (i + 1) % cols == 0 {
                    grid = grid.push(cur);
                    cur = row![].spacing(8);
                }
            }
            if !emojis.is_empty() && !emojis.len().is_multiple_of(cols) {
                grid = grid.push(cur);
            }
            scrollable(grid).into()
        }
        LauncherMode::Clipboard => {
            let mut col = column![].spacing(4);
            for (i, entry) in state.launcher.clipboard.iter().enumerate() {
                col = col.push(
                    button(text(entry).size(12))
                        .on_press(Message::LauncherInput(entry.clone()))
                        .padding(6)
                        .style(style::item(palette, i == selected)),
                );
            }
            if state.launcher.clipboard.is_empty() {
                col = col.push(
                    text("Clipboard empty")
                        .size(12)
                        .color(style::muted(palette)),
                );
            }
            let preview = state
                .launcher
                .clipboard
                .get(selected)
                .cloned()
                .unwrap_or_default();
            row![
                scrollable(col).width(300),
                container(text(preview).size(12))
                    .padding(8)
                    .width(300)
                    .style(style::featured(palette))
            ]
            .spacing(8)
            .into()
        }
        LauncherMode::Theme => {
            let schemes = zex_core::theme::matugen::SCHEMES;
            let mut col = column![].spacing(4);
            for s in schemes {
                let is_sel = *s == state.config.appearance.wallcolors.color_scheme;
                col = col.push(
                    button(text(s).size(12))
                        .on_press(Message::LauncherInput(s.to_string()))
                        .padding(6)
                        .style(style::item(palette, is_sel)),
                );
            }
            scrollable(col).into()
        }
        LauncherMode::Calculator => {
            let res = state
                .launcher
                .calc_result
                .clone()
                .unwrap_or_else(|| "…".into());
            column![
                text(state.launcher.query.clone()).size(14),
                text(res).size(18)
            ]
            .spacing(8)
            .into()
        }
        LauncherMode::Windows => {
            column![text("No windows").size(12).color(style::muted(palette))].into()
        }
        LauncherMode::Ai => column![
            text("AI mode - streaming placeholder")
                .size(12)
                .color(style::muted(palette))
        ]
        .into(),
        LauncherMode::Actions | LauncherMode::Combined => {
            let filtered = &state.launcher.filtered;
            let featured: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> =
                if let Some(app) = filtered.get(selected) {
                    let r = column![
                        text(&app.title).size(18),
                        text(&app.id).size(10).color(style::muted(palette))
                    ]
                    .spacing(2);
                    container(r)
                        .padding(10)
                        .style(style::featured(palette))
                        .into()
                } else {
                    text("No results")
                        .size(14)
                        .color(style::muted(palette))
                        .into()
                };
            let mut list = column![].spacing(2);
            for (i, app) in
                filtered
                    .iter()
                    .enumerate()
                    .skip(if filtered.is_empty() { 0 } else { 1 })
            {
                list = list.push(
                    button(text(&app.title).size(14))
                        .on_press(Message::LauncherEnter)
                        .padding([7, 8])
                        .width(iced::Fill)
                        .style(style::item(palette, i + 1 == selected)),
                );
            }
            let pinned = {
                let mut r = row![].spacing(6);
                for app in state.launcher.apps.iter().take(8) {
                    r = r.push(
                        button(text(&app.title).size(10))
                            .on_press(Message::LauncherEnter)
                            .padding(4)
                            .style(style::item(palette, false)),
                    );
                }
                r
            };
            column![featured, scrollable(list), pinned]
                .spacing(8)
                .into()
        }
    };

    let nav_button = |label: &'static str, msg: Message| {
        button(text(label).size(12).color(style::muted(palette)))
            .on_press(msg)
            .padding(4)
            .style(style::item(palette, false))
    };
    let nav = row![
        nav_button("↑", Message::LauncherMove(-1)),
        nav_button("↓", Message::LauncherMove(1)),
        nav_button("Esc", Message::LauncherEsc),
        nav_button("⌫", Message::LauncherBack),
    ]
    .spacing(4);

    let mut col = column![input, tabs].spacing(8);
    if let Some(b) = bc {
        col = col.push(b);
    }
    col = col.push(nav).push(content);

    let inner = column![col]
        .spacing(10)
        .padding(14)
        .width(state.config.interface.launcher.width as f32);

    container(container(inner).style(style::window(palette)))
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4).into()),
            ..Default::default()
        })
        .into()
}

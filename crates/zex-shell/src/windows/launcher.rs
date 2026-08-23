use crate::app::{LauncherMode, Message, State};
use iced::widget::{button, column, container, row, scrollable, text, text_input};

fn mode_tabs<'a>(
    mode: LauncherMode,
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
        let mut b = button(text(label).size(10))
            .on_press(Message::LauncherMode(m))
            .padding(6);
        if m == mode {
            b = b.style(button::primary);
        }
        r = r.push(b);
    }
    r.into()
}

fn breadcrumb<'a>(
    submenu: &'a [String],
) -> Option<iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer>> {
    if submenu.is_empty() {
        return None;
    }
    let mut r =
        row![button(text("‹ Back").size(10)).on_press(Message::LauncherSubmenuPop)].spacing(8);
    for s in submenu {
        r = r.push(text(s).size(10));
    }
    Some(r.into())
}

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let selected = state.launcher.selected;
    let mode = state.launcher.mode;

    let input = text_input("Search", &state.launcher.query)
        .on_input(Message::LauncherInput)
        .on_submit(Message::LauncherEnter)
        .padding(10);

    let tabs = mode_tabs(mode);

    let bc = breadcrumb(&state.launcher.submenu);

    let content: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> = match mode {
        LauncherMode::Emojis => {
            let lower = state.launcher.query.to_lowercase();
            let query = state.launcher.query.clone();
            let emojis: Vec<String> = emojis::iter()
                .filter(|e| {
                    lower.is_empty() || e.name().contains(&lower) || e.as_str().contains(&query)
                })
                .take(48)
                .map(|e| e.as_str().to_string())
                .collect();
            let mut grid = column![].spacing(8);
            let mut cur = row![].spacing(8);
            for (i, e) in emojis.iter().enumerate() {
                let mut b = button(text(e.clone()).size(18))
                    .on_press(Message::LauncherInput(e.clone()))
                    .padding(8);
                if i == selected {
                    b = b.style(button::primary);
                }
                cur = cur.push(b);
                if (i + 1) % 8 == 0 {
                    grid = grid.push(cur);
                    cur = row![].spacing(8);
                }
            }
            if !emojis.is_empty() && emojis.len() % 8 != 0 {
                grid = grid.push(cur);
            }
            scrollable(grid).into()
        }
        LauncherMode::Clipboard => {
            let mut col = column![].spacing(4);
            for (i, entry) in state.launcher.clipboard.iter().enumerate() {
                let mut b = button(text(entry).size(12))
                    .on_press(Message::LauncherInput(entry.clone()))
                    .padding(6);
                if i == selected {
                    b = b.style(button::primary);
                }
                col = col.push(b);
            }
            if state.launcher.clipboard.is_empty() {
                col = col.push(text("Clipboard empty").size(12));
            }
            let preview = state
                .launcher
                .clipboard
                .get(selected)
                .cloned()
                .unwrap_or_default();
            row![
                scrollable(col).width(300),
                container(text(preview).size(12)).padding(8).width(300)
            ]
            .spacing(8)
            .into()
        }
        LauncherMode::Theme => {
            let schemes = zex_core::theme::matugen::SCHEMES;
            let mut col = column![].spacing(4);
            for s in schemes {
                let is_sel = *s == state.config.appearance.wallcolors.color_scheme;
                let mut b = button(text(s).size(12))
                    .on_press(Message::LauncherInput(s.to_string()))
                    .padding(6);
                if is_sel {
                    b = b.style(button::primary);
                }
                col = col.push(b);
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
        LauncherMode::Windows => column![text("No windows").size(12)].into(),
        LauncherMode::Ai => column![text("AI mode - streaming placeholder").size(12)].into(),
        LauncherMode::Actions | LauncherMode::Combined => {
            let filtered = &state.launcher.filtered;
            let featured: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> =
                if let Some(app) = filtered.get(selected) {
                    let r = column![text(&app.title).size(18), text(&app.id).size(10)].spacing(2);
                    container(r)
                        .padding(10)
                        .style(|_: &iced::Theme| container::Style {
                            background: Some(iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08).into()),
                            ..Default::default()
                        })
                        .into()
                } else {
                    text("No results").size(14).into()
                };
            let mut list = column![].spacing(4);
            for (i, app) in
                filtered
                    .iter()
                    .enumerate()
                    .skip(if filtered.is_empty() { 0 } else { 1 })
            {
                let mut b = button(text(&app.title).size(14))
                    .on_press(Message::LauncherEnter)
                    .padding(6);
                if i + 1 == selected {
                    b = b.style(button::primary);
                }
                list = list.push(b);
            }
            let pinned = {
                let mut r = row![].spacing(6);
                for app in state.launcher.apps.iter().take(8) {
                    r = r.push(
                        button(text(&app.title).size(10))
                            .on_press(Message::LauncherEnter)
                            .padding(4),
                    );
                }
                r
            };
            column![featured, scrollable(list), pinned]
                .spacing(8)
                .into()
        }
    };

    let nav = row![
        button(text("↑").size(12)).on_press(Message::LauncherMove(-1)),
        button(text("↓").size(12)).on_press(Message::LauncherMove(1)),
        button(text("Esc").size(12)).on_press(Message::LauncherEsc),
        button(text("⌫").size(12)).on_press(Message::LauncherBack),
    ]
    .spacing(8);

    let mut col = column![input, tabs].spacing(8);
    if let Some(b) = bc {
        col = col.push(b);
    }
    col = col.push(nav).push(content);

    let inner = column![col].spacing(10).padding(14).width(600);

    container(inner)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4).into()),
            ..Default::default()
        })
        .into()
}

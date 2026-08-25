use iced::Theme;
use iced::widget::{Row, container, text};
use iced::{Border, Color, Element};
use zex_core::theme::palette::Palette;

use crate::app::{Message, State};
use crate::bar::widgets::workspaces::Options as WsOpts;
use crate::bar::{
    layout::{Area, Layout, Module},
    styles::{self, Side},
    widgets::{battery, clock, media, system_tray, tasks, window_info, workspaces},
};

const PILL_RADIUS: f32 = 999.0;
const GROUP_ROUND: f32 = 20.0;
const MODULE_OUTER: f32 = 20.0;
const MODULE_INNER: f32 = 5.0;

/// Group radius: floating = full pill; hugging rounds only the corners facing away from the bar's screen edge.
fn group_radius(style: &styles::BarStyle, is_floating: bool) -> iced::border::Radius {
    if is_floating {
        return PILL_RADIUS.into();
    }
    match style.side {
        Side::Top => iced::border::Radius {
            bottom_left: GROUP_ROUND,
            bottom_right: GROUP_ROUND,
            ..Default::default()
        },
        Side::Bottom => iced::border::Radius {
            top_left: GROUP_ROUND,
            top_right: GROUP_ROUND,
            ..Default::default()
        },
        Side::Left => iced::border::Radius {
            top_right: GROUP_ROUND,
            bottom_right: GROUP_ROUND,
            ..Default::default()
        },
        Side::Right => iced::border::Radius {
            top_left: GROUP_ROUND,
            bottom_left: GROUP_ROUND,
            ..Default::default()
        },
    }
}

fn group_container<'a>(
    row: Row<'a, Message, Theme, iced_wgpu::Renderer>,
    palette: &Palette,
    style: &styles::BarStyle,
    empty: bool,
) -> Element<'a, Message, Theme, iced_wgpu::Renderer> {
    let separated = style.css_classes.contains(&"separated");
    let floating = style.css_classes.contains(&"floating");
    let module_backgrounds = style.css_classes.contains(&"module-backgrounds");

    // Groups only paint their own background when separated; otherwise the single outer bar background covers everything.
    let background = if separated && !empty {
        Some(Color::from(palette.background).into())
    } else {
        None
    };
    let radius = if separated && !empty {
        group_radius(style, floating)
    } else {
        Default::default()
    };

    let padded = row
        .padding(5)
        .spacing(if module_backgrounds { 2 } else { 6 });
    container(padded)
        .style(move |_: &Theme| container::Style {
            background,
            border: Border {
                radius,
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Per-module pill for `module-backgrounds`: surface_container bg, 5px radius, 20px on the outer corners of the first/last item in a group.
fn module_wrap<'a>(
    el: Element<'a, Message, Theme, iced_wgpu::Renderer>,
    palette: &Palette,
    is_first: bool,
    is_last: bool,
) -> Element<'a, Message, Theme, iced_wgpu::Renderer> {
    let radius = iced::border::Radius {
        top_left: if is_first { MODULE_OUTER } else { MODULE_INNER },
        bottom_left: if is_first { MODULE_OUTER } else { MODULE_INNER },
        top_right: if is_last { MODULE_OUTER } else { MODULE_INNER },
        bottom_right: if is_last { MODULE_OUTER } else { MODULE_INNER },
    };
    let bg = Color::from(palette.surface_container);
    container(el)
        .padding([2, 8])
        .style(move |_: &Theme| container::Style {
            background: Some(bg.into()),
            border: Border {
                radius,
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

fn wrap_modules<'a>(
    mut items: Vec<Element<'a, Message, Theme, iced_wgpu::Renderer>>,
    palette: &Palette,
    module_backgrounds: bool,
) -> Vec<Element<'a, Message, Theme, iced_wgpu::Renderer>> {
    if !module_backgrounds || items.is_empty() {
        return items;
    }
    let last = items.len() - 1;
    items
        .drain(..)
        .enumerate()
        .map(|(i, el)| module_wrap(el, palette, i == 0, i == last))
        .collect()
}

pub fn view<'a>(
    _monitor: usize,
    bar_id: u8,
    state: &'a State,
) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let cfg = &state.config.interface;
    let bar: &dyn styles::BarLike = if bar_id == 0 { &cfg.bar } else { &cfg.bar2 };
    let style = styles::compute(bar);
    let layout = Layout::new(&cfg.modules);
    let _ = layout.placements();
    let _ = layout.bar_in_use(bar_id);
    if layout.is_empty() {
        return container(text("").size(0)).into();
    }
    let _ = Area::ALL;
    let _ = Area::Left.as_css_class();
    let _ = styles::Side::parse(bar.side()).is_vertical();
    let palette = &state.palette;

    let mut left: Vec<Element<'a, Message, Theme, iced_wgpu::Renderer>> = Vec::new();
    let mut center: Vec<Element<'a, Message, Theme, iced_wgpu::Renderer>> = Vec::new();
    let mut right: Vec<Element<'a, Message, Theme, iced_wgpu::Renderer>> = Vec::new();

    let ws_style = workspaces::Style::from_settings(&cfg.modules.options.workspaces_style);
    let ws_opts = WsOpts {
        style: ws_style,
        fixed: cfg.modules.options.fixed_workspaces_enabled,
        amount: cfg.modules.options.fixed_workspaces_amount as usize,
        vertical: bar.vertical(),
        display_offset: 0,
    };

    for p in layout.for_bar(bar_id) {
        if !p.visible {
            continue;
        }
        let trunc = state.config.interface.modules.options.truncation_length;
        let w: Element<'a, Message, Theme, iced_wgpu::Renderer> = match p.module {
            Module::Launcher => text("≡").size(14).into(),
            Module::WindowInfo => window_info::view(
                state.active_window.as_ref(),
                bar.vertical(),
                false,
                bar.density() < 0,
                trunc,
            ),
            Module::Media => media::view(
                &state.mpris_players,
                bar.vertical(),
                false,
                bar.density() < 0,
                trunc,
            ),
            Module::Workspaces => workspaces::view(
                &state.compositor_workspaces,
                &state.compositor_windows,
                ws_opts,
                palette,
            ),
            Module::Tasks => tasks::view(
                &state.launcher.apps,
                &state.compositor_windows,
                state.active_window.as_ref(),
                bar.vertical(),
                bar.side(),
                bar.density(),
            ),
            Module::RecordingIndicator => text("●").size(12).into(),
            Module::SystemInfoTray => {
                let wifi_enabled = state
                    .network_nm
                    .as_ref()
                    .map(|s| s.wifi_enabled)
                    .unwrap_or(false);
                let wifi_connected = state
                    .network_nm
                    .as_ref()
                    .map(|s| !s.access_points.is_empty())
                    .unwrap_or(false);
                let wifi_strength = state
                    .network_nm
                    .as_ref()
                    .and_then(|s| s.access_points.first().map(|ap| ap.strength));
                let wifi_icon = system_tray::wifi_icon(wifi_enabled, wifi_connected, wifi_strength);
                let tray =
                    system_tray::view(&state.tray_items, state.audio_volume, state.audio_muted);
                let batt = battery::view(&state.batteries);
                let wifi_el: Element<'a, Message, iced::Theme, iced_wgpu::Renderer> =
                    if let Some(icon) = wifi_icon {
                        crate::font::icon(icon).size(14).into()
                    } else {
                        Row::new().into()
                    };
                Row::new()
                    .spacing(4)
                    .push(wifi_el)
                    .push(tray)
                    .push(batt)
                    .into()
            }
            Module::Clock => clock::view(&state.config),
        };
        match p.area {
            Area::Left => left.push(w),
            Area::Center => center.push(w),
            Area::Right => right.push(w),
        }
    }

    let module_backgrounds = style.css_classes.contains(&"module-backgrounds");
    let (left_empty, center_empty, right_empty) =
        (left.is_empty(), center.is_empty(), right.is_empty());
    left = wrap_modules(left, palette, module_backgrounds);
    center = wrap_modules(center, palette, module_backgrounds);
    right = wrap_modules(right, palette, module_backgrounds);

    let left_row = Row::with_children(left);
    let center_row = Row::with_children(center);
    let right_row = Row::with_children(right);

    let left_group = group_container(left_row, palette, &style, left_empty);
    let center_group = group_container(center_row, palette, &style, center_empty);
    let right_group = group_container(right_row, palette, &style, right_empty);

    let inner = Row::new()
        .push(left_group)
        .push(container(center_group).center_x(iced::Fill))
        .push(right_group)
        .spacing(8)
        .padding(if style.thickness == 40 { 6 } else { 4 })
        .align_y(iced::Alignment::Center);

    // When separated, the outer bar stays transparent; each group paints its own background instead.
    let separated = style.css_classes.contains(&"separated");
    let bg = if bar.bar_background() && !separated {
        Some(Color::from(palette.surface).into())
    } else {
        None
    };
    let outer_radius = if style.css_classes.contains(&"floating") {
        PILL_RADIUS.into()
    } else if style.css_classes.contains(&"round") {
        group_radius(&style, false)
    } else {
        Default::default()
    };
    let border = if style.css_classes.contains(&"floating") && !separated {
        Border {
            color: {
                let c: Color = palette.outline_variant.into();
                Color { a: 0.5, ..c }
            },
            width: 1.0,
            radius: outer_radius,
        }
    } else {
        Border {
            radius: outer_radius,
            ..Default::default()
        }
    };

    container(inner)
        .style(move |_: &Theme| container::Style {
            background: bg,
            border,
            ..Default::default()
        })
        .into()
}

pub fn title(monitor: usize, bar_id: u8) -> String {
    if bar_id == 0 {
        format!("zex-bar-{monitor}")
    } else {
        format!("zex-bar2-{monitor}")
    }
}

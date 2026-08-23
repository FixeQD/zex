use iced::widget::{button, column, container, row, scrollable, text};
use crate::app::{Message, State};

pub fn view<'a>(state: &'a State) -> iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> {
    let tabs = [
        ("Quick", crate::app::Tab::Quick),
        ("Appearance", crate::app::Tab::Appearance),
        ("Interface", crate::app::Tab::Interface),
        ("Services", crate::app::Tab::Services),
        ("About", crate::app::Tab::About),
    ];
    let mut tabs_row = row![].spacing(4);
    for (label, tab) in tabs {
        let mut b = button(text(label).size(12)).on_press(Message::SettingsTab(tab)).padding(8);
        if state.settings.active_tab == tab {
            b = b.style(button::primary);
        }
        tabs_row = tabs_row.push(b);
    }
    let content: iced::Element<'a, Message, iced::Theme, iced_wgpu::Renderer> = match state.settings.active_tab {
        crate::app::Tab::Quick => column![text("Quick").size(16), text(state.config.appearance.wallcolors.wallpaper_path.clone()).size(12)].spacing(8).padding(12).into(),
        crate::app::Tab::Appearance => column![text("Appearance").size(16)].spacing(8).padding(12).into(),
        crate::app::Tab::Interface => column![text("Interface").size(16)].spacing(8).padding(12).into(),
        crate::app::Tab::Services => column![text("Services").size(16)].spacing(8).padding(12).into(),
        crate::app::Tab::About => column![text("Zex Shell").size(18), text(env!("CARGO_PKG_VERSION")).size(12)].spacing(8).padding(12).into(),
    };
    let col = column![tabs_row, scrollable(content).height(400)].spacing(12).padding(12).width(700);
    container(col)
        .center_x(iced::Fill)
        .center_y(iced::Fill)
        .width(700)
        .height(550)
        .style(|_: &iced::Theme| container::Style {
            background: Some(iced::Color::from_rgba(0.1, 0.1, 0.1, 0.95).into()),
            border: iced::Border { radius: 16.0.into(), ..Default::default() },
            ..Default::default()
        })
        .into()
}

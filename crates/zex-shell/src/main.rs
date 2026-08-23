use anyhow::Result;
use iced::Program;
use iced_exwlshell::settings::StartMode;
use zex_core::{Settings, SettingsStore};

mod app;
mod bar;
mod font;
mod lockscreen;
mod services_bridge;
mod widgets;
mod windows;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let settings = SettingsStore::load()
        .map(|s| s.get().clone())
        .unwrap_or_default();

    let theme = zex_core::theme::theme_from_settings(&settings);
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = font::load().into_iter().collect();

    let boot = {
        let settings = settings.clone();
        let theme = theme.clone();
        move || {
            let (_tx2, rx2) = flume::unbounded();
            let (handles, _) = services_bridge::spawn_all_services(settings.clone());
            let st = app::State::new(settings.clone(), theme.clone(), handles, rx2);
            (st, iced::Task::<app::Message>::none())
        }
    };

    let iced_settings = iced_exwlshell::settings::Settings {
        layer_settings: iced_exwlshell::settings::LayerShellSettings {
            anchor: iced_exwlshell::reexport::Anchor::all(),
            layer: iced_exwlshell::reexport::Layer::Top,
            exclusive_zone: 0,
            start_mode: StartMode::Background,
            ..Default::default()
        },
        fonts: fonts.clone(),
        default_font: font::font(),
        ..Default::default()
    };

    fn update(state: &mut app::State, message: app::Message) -> iced::Task<app::Message> {
        <app::ZexProgram as iced::Program>::update(&app::ZexProgram, state, message)
    }

    fn view(state: &app::State, window: iced_core::window::Id) -> iced_core::Element<app::Message, iced::Theme, iced_wgpu::Renderer> {
        <app::ZexProgram as iced::Program>::view(&app::ZexProgram, state, window)
    }

    fn theme_fn(state: &app::State, window: iced_core::window::Id) -> Option<iced::Theme> {
        <app::ZexProgram as iced::Program>::theme(&app::ZexProgram, state, window)
    }

    fn subscription(state: &app::State) -> iced::Subscription<app::Message> {
        <app::ZexProgram as iced::Program>::subscription(&app::ZexProgram, state)
    }

    let boot = {
        let settings = settings.clone();
        let theme = theme.clone();
        move || {
            let (_tx2, rx2) = flume::unbounded();
            let (handles, _) = services_bridge::spawn_all_services(settings.clone());
            let st = app::State::new(settings.clone(), theme.clone(), handles, rx2);
            (st, iced::Task::<app::Message>::none())
        }
    };

    let iced_settings = iced_exwlshell::settings::Settings {
        layer_settings: iced_exwlshell::settings::LayerShellSettings {
            anchor: iced_exwlshell::reexport::Anchor::all(),
            layer: iced_exwlshell::reexport::Layer::Top,
            exclusive_zone: 0,
            start_mode: StartMode::Background,
            ..Default::default()
        },
        fonts: fonts.clone(),
        default_font: font::font(),
        ..Default::default()
    };

    iced_exwlshell::daemon(
        move || {
            let (_tx2, rx2) = flume::unbounded();
            let (handles, _) = services_bridge::spawn_all_services(settings.clone());
            let st = app::State::new(settings.clone(), theme.clone(), handles, rx2);
            (st, iced::Task::<app::Message>::none())
        },
        "zex-shell",
        update,
        view,
    )
    .subscription(subscription)
    .theme(theme_fn)
    .settings(iced_settings)
    .run()
    .map_err(|e| anyhow::anyhow!("{e:?}"))?;

    Ok(())
}

fn update(state: &mut app::State, message: app::Message) -> iced::Task<app::Message> {
    <app::ZexProgram as iced::Program>::update(&app::ZexProgram, state, message)
}

fn view(state: &app::State, window: iced_core::window::Id) -> iced_core::Element<app::Message, iced::Theme, iced_wgpu::Renderer> {
    <app::ZexProgram as iced::Program>::view(&app::ZexProgram, state, window)
}

fn theme_fn(state: &app::State, window: iced_core::window::Id) -> Option<iced::Theme> {
    <app::ZexProgram as iced::Program>::theme(&app::ZexProgram, state, window)
}

fn subscription(state: &app::State) -> iced::Subscription<app::Message> {
    <app::ZexProgram as iced::Program>::subscription(&app::ZexProgram, state)
}
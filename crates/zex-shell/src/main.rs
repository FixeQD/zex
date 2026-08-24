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

fn update(state: &mut app::State, message: app::Message) -> iced::Task<app::Message> {
    <app::ZexProgram as iced::Program>::update(&app::ZexProgram, state, message)
}

fn view(
    state: &app::State,
    window: iced_core::window::Id,
) -> iced_core::Element<app::Message, iced::Theme, iced_wgpu::Renderer> {
    <app::ZexProgram as iced::Program>::view(&app::ZexProgram, state, window)
}

fn theme_fn(state: &app::State, window: iced_core::window::Id) -> Option<iced::Theme> {
    <app::ZexProgram as iced::Program>::theme(&app::ZexProgram, state, window)
}

fn subscription(state: &app::State) -> iced::Subscription<app::Message> {
    <app::ZexProgram as iced::Program>::subscription(&app::ZexProgram, state)
}

/// Tasks fired once at startup to open the configured bar(s)
/// Without this, `boot()` returns `Task::none()` and nothing is ever shown
fn initial_windows(settings: &Settings) -> iced::Task<app::Message> {
    let mut tasks = vec![iced::Task::done(app::Message::OpenLayerShell(
        app::WindowKind::Bar {
            monitor: 0,
            bar_id: 0,
        },
    ))];
    tracing::info!("startup: requesting primary bar (monitor 0)");

    if settings.interface.bar2.enabled {
        tracing::info!("startup: bar2 enabled in settings, requesting secondary bar (monitor 0)");
        tasks.push(iced::Task::done(app::Message::OpenLayerShell(
            app::WindowKind::Bar {
                monitor: 0,
                bar_id: 1,
            },
        )));
    } else {
        tracing::debug!("startup: bar2 disabled in settings, skipping");
    }

    iced::Task::batch(tasks)
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tracing::info!("zex-shell starting up");

    let settings = match SettingsStore::load() {
        Ok(store) => {
            tracing::info!("settings loaded from disk");
            store.get().clone()
        }
        Err(e) => {
            tracing::warn!(error = %e, "failed to load settings, using defaults");
            Settings::default()
        }
    };

    let theme = zex_core::theme::theme_from_settings(&settings);
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = font::load().into_iter().collect();
    tracing::debug!(font_count = fonts.len(), "fonts loaded");

    let boot = {
        let settings = settings.clone();
        let theme = theme.clone();
        move || {
            tracing::debug!("boot: spawning services");
            let (_tx2, rx2) = flume::unbounded();
            let (handles, _) = services_bridge::spawn_all_services(settings.clone());
            let st = app::State::new(settings.clone(), theme.clone(), handles, rx2);
            let open_windows = initial_windows(&settings);
            tracing::debug!("boot: initial state ready, initial window tasks dispatched");
            (st, open_windows)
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

    let result = iced_exwlshell::daemon(boot, "zex-shell", update, view)
        .subscription(subscription)
        .theme(theme_fn)
        .settings(iced_settings)
        .run();

    match result {
        Ok(()) => {
            tracing::info!("zex-shell exited cleanly");
            Ok(())
        }
        Err(e) => {
            tracing::error!(error = ?e, "zex-shell runtime exited with an error");
            Err(anyhow::anyhow!("{e:?}"))
        }
    }
}

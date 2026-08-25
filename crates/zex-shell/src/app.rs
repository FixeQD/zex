use std::collections::HashMap;

use iced::Theme;
use iced::futures::SinkExt;
use iced::window::Id as IcedId;
use iced_exwlshell::actions::{
    ExwlShellCustomAction, ExwlShellCustomActionWithId, IcedXdgWindowSettings,
};
use iced_exwlshell::reexport::NewLayerShellSettings;
use iced_exwlshell::{FromShellInfo, NewShellInfo};
use zex_core::Settings;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WindowKind {
    Bar { monitor: usize, bar_id: u8 },
    Launcher,
    QuickCenter,
    Osd,
    PowerMenu,
    Wallpaper { monitor: usize },
    Corner { name: String },
    Notification { monitor: usize },
    Lockscreen { monitor: usize },
    Settings,
}

impl WindowKind {
    #[allow(dead_code)]
    pub fn all() -> Vec<Self> {
        vec![
            Self::Bar {
                monitor: 0,
                bar_id: 0,
            },
            Self::Launcher,
            Self::QuickCenter,
            Self::Osd,
            Self::PowerMenu,
            Self::Wallpaper { monitor: 0 },
            Self::Corner {
                name: "top-left".into(),
            },
            Self::Notification { monitor: 0 },
            Self::Lockscreen { monitor: 0 },
            Self::Settings,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaseWindowKind {
    Settings,
}

#[derive(Debug, Clone)]
pub struct WindowState {
    pub kind: WindowKind,
}

pub struct ServiceHandles {
    pub recorder_tx: flume::Sender<zex_services::recorder::RecorderCmd>,
    pub compositor: Option<std::sync::Arc<dyn zex_services::compositor::Compositor>>,
}

impl Default for ServiceHandles {
    fn default() -> Self {
        let (recorder_tx, _) = flume::unbounded();
        Self {
            recorder_tx,
            compositor: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ServiceEvent {
    Recorder(zex_services::recorder::RecorderEvent),
    Compositor(zex_services::compositor::CompositorEvent),
    Lock(zex_services::lockscreen::LockEvent),
}

#[derive(Debug, Clone)]
pub enum IpcRequest {
    OpenWindow(String),
    ToggleWindow(String),
    CloseWindow(String),
    RunCommand(String),
    Lock,
    Reload,
    Quit,
}

#[derive(Debug, Clone, Default)]
pub struct LockscreenState {
    pub password: String,
    pub error: Option<String>,
    pub busy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LauncherMode {
    #[default]
    Combined,
    Emojis,
    Clipboard,
    Theme,
    Calculator,
    Windows,
    Actions,
    Ai,
}

const ALL_MODES: [LauncherMode; 8] = [
    LauncherMode::Combined,
    LauncherMode::Emojis,
    LauncherMode::Clipboard,
    LauncherMode::Theme,
    LauncherMode::Calculator,
    LauncherMode::Windows,
    LauncherMode::Actions,
    LauncherMode::Ai,
];

fn launcher_window_ids(state: &State) -> Vec<IcedId> {
    state
        .windows
        .iter()
        .filter(|(_, ws)| matches!(ws.kind, WindowKind::Launcher))
        .map(|(id, _)| *id)
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct LauncherState {
    pub query: String,
    pub selected: usize,
    pub mode: LauncherMode,
    pub submenu: Vec<String>,
    pub apps: Vec<zex_launcher::apps::AppInfo>,
    pub filtered: Vec<zex_launcher::apps::AppInfo>,
    pub calc_result: Option<String>,
    pub clipboard: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Quick,
    Appearance,
    Interface,
    Services,
    Network,
    Bluetooth,
    About,
}

#[derive(Debug, Clone, Default)]
pub struct SettingsState {
    pub active_tab: Tab,
}

pub struct State {
    pub config: Settings,
    pub theme: Theme,
    pub windows: HashMap<IcedId, WindowState>,
    pub pending_windows: Vec<(WindowKind, IcedId)>,
    pub pending_lock: bool,
    pub pending_base_windows: Vec<(BaseWindowKind, IcedId)>,
    pub services: ServiceHandles,
    pub ipc_rx: Option<flume::Receiver<IpcRequest>>,
    pub event_rx: Option<flume::Receiver<ServiceEvent>>,
    pub lockscreen: LockscreenState,
    pub launcher: LauncherState,
    pub settings: SettingsState,
    pub network_nm: Option<zex_services::networkmanager::NetworkSnapshot>,
    pub network_iwd: Option<zex_services::iwd::Snapshot>,
    pub bluetooth: Option<zex_services::bluetooth::BluetoothSnapshot>,
    pub palette: zex_core::theme::palette::Palette,
    pub compositor_workspaces: Vec<zex_services::compositor::WorkspaceInfo>,
    pub compositor_windows: Vec<zex_services::compositor::WindowInfo>,
    pub active_window: Option<zex_services::compositor::WindowInfo>,
    pub tray_items: Vec<zex_services::tray::TrayItem>,
    pub audio_volume: f32,
    pub audio_muted: bool,
    pub batteries: Vec<zex_services::upower::Battery>,
    pub mpris_players: Vec<zex_services::mpris::MprisPlayer>,
}

impl State {
    pub fn new(
        config: Settings,
        theme: Theme,
        services: ServiceHandles,
        ipc_rx: flume::Receiver<IpcRequest>,
        event_rx: flume::Receiver<ServiceEvent>,
    ) -> Self {
        let apps = zex_launcher::apps::load_apps(None).unwrap_or_default();
        let (workspaces, windows, active) = if let Some(comp) = services.compositor.as_deref() {
            crate::services::compositor::fetch_all(comp)
        } else {
            (
                vec![
                    zex_services::compositor::WorkspaceInfo {
                        id: 1,
                        name: "1".into(),
                        active: true,
                        focused: true,
                    },
                    zex_services::compositor::WorkspaceInfo {
                        id: 2,
                        name: "2".into(),
                        active: false,
                        focused: false,
                    },
                    zex_services::compositor::WorkspaceInfo {
                        id: 3,
                        name: "3".into(),
                        active: false,
                        focused: false,
                    },
                    zex_services::compositor::WorkspaceInfo {
                        id: 4,
                        name: "4".into(),
                        active: false,
                        focused: false,
                    },
                    zex_services::compositor::WorkspaceInfo {
                        id: 5,
                        name: "5".into(),
                        active: false,
                        focused: false,
                    },
                ],
                vec![
                    zex_services::compositor::WindowInfo {
                        address: "0x01".into(),
                        title: "Ghostty — zex".into(),
                        class: "ghostty".into(),
                        workspace: 1,
                        focused: true,
                    },
                    zex_services::compositor::WindowInfo {
                        address: "0x02".into(),
                        title: "Firefox — GitHub".into(),
                        class: "firefox".into(),
                        workspace: 1,
                        focused: false,
                    },
                ],
                Some(zex_services::compositor::WindowInfo {
                    address: "0x01".into(),
                    title: "Ghostty — zex".into(),
                    class: "ghostty".into(),
                    workspace: 1,
                    focused: true,
                }),
            )
        };
        Self {
            config,
            theme,
            windows: HashMap::new(),
            pending_windows: Vec::new(),
            pending_lock: false,
            pending_base_windows: Vec::new(),
            services,
            ipc_rx: Some(ipc_rx),
            event_rx: Some(event_rx),
            lockscreen: LockscreenState::default(),
            palette: zex_core::theme::palette::Palette::default_for(true),
            launcher: LauncherState {
                filtered: apps.clone(),
                apps,
                clipboard: vec!["hello world".into(), "test".into()],
                ..Default::default()
            },
            settings: SettingsState::default(),
            network_nm: None,
            network_iwd: None,
            bluetooth: None,
            compositor_workspaces: workspaces,
            compositor_windows: windows,
            active_window: active,
            tray_items: vec![],
            audio_volume: 0.72,
            audio_muted: false,
            batteries: vec![zex_services::upower::Battery {
                path: "/org/freedesktop/UPower/devices/battery_BAT0".into(),
                percent: 78.0,
                state: zex_services::upower::BatteryState::Discharging,
                is_present: true,
            }],
            mpris_players: vec![zex_services::mpris::MprisPlayer {
                name: "spotify".into(),
                identity: "Spotify".into(),
                info: zex_services::mpris::MediaInfo {
                    title: "Lo-Fi Beats".into(),
                    artist: vec!["Chillhop".into()],
                    album: "Study Session".into(),
                    art_url: None,
                    length_us: None,
                    playback_status: zex_services::mpris::PlaybackStatus::Playing,
                },
            }],
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    ThemeChanged(Theme),
    SettingsChanged(Box<Settings>),
    WindowCreated(WindowKind, IcedId),
    BaseWindowCreated(BaseWindowKind, IcedId),
    LockCreated(IcedId),
    CloseWindow(IcedId),
    OpenLayerShell(WindowKind),
    OpenBaseWindow(BaseWindowKind),
    OpenSettings,
    CloseSettings,
    LockRequested,
    AuthResult(bool),
    ServiceEvent(ServiceEvent),
    IpcRequest(IpcRequest),
    ShellEvent(()),
    SwitchWorkspace(i32),
    MediaPlayPause(String),
    FocusWindow(String),
    TrayActivate(String),
    LockscreenInput(String),
    LockscreenSubmit,
    LockscreenCancel,
    LauncherInput(String),
    LauncherMove(i32),
    LauncherEnter,
    LauncherEsc,
    LauncherBack,
    LauncherMode(LauncherMode),
    LauncherNextMode,
    LauncherPrevMode,
    LauncherSubmenuPush(String),
    LauncherSubmenuPop,
    SettingsTab(Tab),
    SettingsWallpaper(String),
    SettingsScheme(String),
    SettingsDarkMode(bool),
    SettingsFont(String),
    SettingsBar1Side(String),
    SettingsBar1Density(i8),
    SettingsBar1Float(bool),
    SettingsBar1Sep(bool),
    SettingsBar1Centered(bool),
    SettingsBar2Enable(bool),
    SettingsBar2Side(String),
    SettingsBar2Density(i8),
    SettingsWorkspacesStyle(String),
    SettingsFixedWs(bool),
    SettingsFixedWsAmount(i32),
    SettingsMilitaryTime(bool),
    SettingsShowDate(bool),
    SettingsSwapDayMonth(bool),
    SettingsShellCorners(bool),
    SettingsScreenCorners(String),
    SettingsNotificationsDnd(bool),
    SettingsNotificationsTimeout(i32),
    SettingsNotificationsMaxPop(u32),
    SettingsRecorderAudio(bool),
    SettingsOsdAnchor(String),
    SettingsOsdVertical(bool),
    SettingsLockscreenBlur(bool),
    SettingsLockscreenClock(bool),
    NetworkScan,
    NetworkNmSnapshot(Result<zex_services::networkmanager::NetworkSnapshot, String>),
    NetworkIwdSnapshot(Result<zex_services::iwd::Snapshot, String>),
    BluetoothScan,
    BluetoothSnapshot(Result<zex_services::bluetooth::BluetoothSnapshot, String>),
    NewLayerShell(NewLayerShellSettings, IcedId),
    NewBaseWindow(IcedXdgWindowSettings, IcedId),
    DoLock,
    DoUnlock,
    RemoveWindow(IcedId),
}

impl TryInto<ExwlShellCustomActionWithId> for Message {
    type Error = Self;
    fn try_into(self) -> Result<ExwlShellCustomActionWithId, Self::Error> {
        match self {
            // Outer id must be None: window doesn't exist yet,
            // else handle_layer_shell_action's readiness gate requeues this forever instead of creating it
            Message::NewLayerShell(settings, id) => Ok(ExwlShellCustomActionWithId(
                None,
                ExwlShellCustomAction::NewLayerShell { settings, id },
            )),
            Message::NewBaseWindow(settings, id) => Ok(ExwlShellCustomActionWithId(
                None,
                ExwlShellCustomAction::NewBaseWindow { settings, id },
            )),
            Message::DoLock => Ok(ExwlShellCustomActionWithId(
                None,
                ExwlShellCustomAction::Lock,
            )),
            Message::DoUnlock => Ok(ExwlShellCustomActionWithId(
                None,
                ExwlShellCustomAction::UnLock,
            )),
            Message::RemoveWindow(id) => Ok(ExwlShellCustomActionWithId(
                Some(id),
                ExwlShellCustomAction::RemoveWindow,
            )),
            other => Err(other),
        }
    }
}

impl FromShellInfo for Message {
    fn get(shell: NewShellInfo) -> Self {
        shell_info_to_message(shell).unwrap_or(Message::ShellEvent(()))
    }
}

pub fn shell_info_to_message(info: NewShellInfo) -> Option<Message> {
    use iced_exwlshell::reexport::WlShellType;
    match info.shell {
        WlShellType::LayerShell => Some(Message::WindowCreated(
            WindowKind::Corner {
                name: format!("layer-{:?}", info.id),
            },
            info.id,
        )),
        WlShellType::SessionLock => Some(Message::WindowCreated(
            WindowKind::Lockscreen { monitor: 0 },
            info.id,
        )),
        WlShellType::XdgTopLevel => Some(Message::WindowCreated(WindowKind::Settings, info.id)),
        WlShellType::PopUp => Some(Message::WindowCreated(
            WindowKind::Notification { monitor: 0 },
            info.id,
        )),
        WlShellType::InputPanel => None,
    }
}

pub struct ZexProgram;

impl iced::Program for ZexProgram {
    type State = State;
    type Message = Message;
    type Theme = Theme;
    type Renderer = iced_wgpu::Renderer;
    type Executor = iced::executor::Default;

    fn name() -> &'static str {
        "zex-shell"
    }

    fn boot(&self) -> (State, iced::Task<Message>) {
        let config = Settings::default();
        let theme = Theme::Dark;
        let services = ServiceHandles::default();
        let (_tx, rx) = flume::unbounded();
        let (_tx2, rx2) = flume::unbounded();
        (
            State::new(config, theme, services, rx, rx2),
            iced::Task::none(),
        )
    }

    fn update(&self, state: &mut State, message: Message) -> iced::Task<Message> {
        match message {
            Message::ThemeChanged(theme) => {
                state.theme = theme;
                iced::Task::none()
            }
            Message::SettingsChanged(config) => {
                state.config = *config;
                iced::Task::none()
            }
            Message::WindowCreated(kind, id) => {
                // shell_info_to_message only knows the raw wayland shell type,
                // not WindowKind, so prefer the kind requested via OpenLayerShell when it has one
                let resolved_kind = if let Some(pos) =
                    state.pending_windows.iter().position(|(_, pid)| *pid == id)
                {
                    state.pending_windows.remove(pos).0
                } else {
                    tracing::warn!(?id, guessed_kind = ?kind, "window created without matching pending request");
                    kind
                };
                state.windows.insert(
                    id,
                    WindowState {
                        kind: resolved_kind,
                    },
                );
                iced::Task::none()
            }
            Message::BaseWindowCreated(_, id) => {
                state.windows.insert(
                    id,
                    WindowState {
                        kind: WindowKind::Corner {
                            name: "settings".into(),
                        },
                    },
                );
                iced::Task::none()
            }
            Message::LockCreated(id) => {
                state.windows.insert(
                    id,
                    WindowState {
                        kind: WindowKind::Corner {
                            name: "lockscreen".into(),
                        },
                    },
                );
                iced::Task::none()
            }
            Message::CloseWindow(id) => {
                let _ = crate::windows::close_window_action(id);
                state.windows.remove(&id);
                iced::Task::none()
            }
            Message::OpenLayerShell(kind) => {
                let id = IcedId::unique();
                tracing::debug!(?kind, ?id, "requesting new layer shell");
                state.pending_windows.push((kind.clone(), id));
                iced::Task::done(crate::windows::create_layer_shell(kind, &state.config, id))
            }
            Message::OpenBaseWindow(kind) => {
                let id = IcedId::unique();
                iced::Task::done(crate::windows::create_base_window(kind, id))
            }
            Message::OpenSettings => {
                let id = IcedId::unique();
                iced::Task::done(crate::windows::create_base_window(
                    BaseWindowKind::Settings,
                    id,
                ))
            }
            Message::CloseSettings => {
                let ids: Vec<IcedId> = state
                    .windows
                    .iter()
                    .filter(|(_, ws)| matches!(ws.kind, WindowKind::Settings))
                    .map(|(id, _)| *id)
                    .collect();
                for id in ids {
                    state.windows.remove(&id);
                }
                iced::Task::none()
            }
            Message::LockRequested => {
                state.pending_lock = true;
                let _ = crate::windows::create_session_lock(IcedId::unique());
                iced::Task::done(Message::DoLock)
            }
            Message::LockscreenInput(s) => {
                state.lockscreen.password = s;
                iced::Task::none()
            }
            Message::LockscreenSubmit => {
                if state.lockscreen.busy {
                    return iced::Task::none();
                }
                let pwd = state.lockscreen.password.clone();
                state.lockscreen.busy = true;
                state.lockscreen.error = None;
                let user = crate::lockscreen::auth::current_user();
                iced::Task::perform(
                    async move {
                        crate::lockscreen::auth::authenticate(&user, zeroize::Zeroizing::new(pwd))
                    },
                    Message::AuthResult,
                )
            }
            Message::LockscreenCancel => {
                state.lockscreen.password.clear();
                state.lockscreen.error = None;
                state.lockscreen.busy = false;
                let ids: Vec<IcedId> = state
                    .windows
                    .iter()
                    .filter(|(_, ws)| matches!(ws.kind, WindowKind::Lockscreen { .. }))
                    .map(|(id, _)| *id)
                    .collect();
                for id in ids {
                    state.windows.remove(&id);
                }
                iced::Task::none()
            }
            Message::AuthResult(success) => {
                state.lockscreen.busy = false;
                if success {
                    state.lockscreen.password.clear();
                    state.lockscreen.error = None;
                    let ids: Vec<IcedId> = state
                        .windows
                        .iter()
                        .filter(|(_, ws)| matches!(ws.kind, WindowKind::Lockscreen { .. }))
                        .map(|(id, _)| *id)
                        .collect();
                    for id in ids {
                        state.windows.remove(&id);
                    }
                    return iced::Task::done(Message::DoUnlock);
                } else {
                    state.lockscreen.error = Some("Authentication failed".into());
                    state.lockscreen.password.clear();
                }
                iced::Task::none()
            }
            Message::ServiceEvent(ev) => match ev {
                ServiceEvent::Lock(_) => iced::Task::done(Message::DoLock),
                ServiceEvent::Compositor(_) => {
                    if let Some(comp) = state.services.compositor.clone() {
                        let (ws, wins, active) =
                            crate::services::compositor::fetch_all(comp.as_ref());
                        state.compositor_workspaces = ws;
                        state.compositor_windows = wins;
                        state.active_window = active;
                    }
                    iced::Task::none()
                }
                ServiceEvent::Recorder(_) => iced::Task::none(),
            },
            Message::IpcRequest(req) => match req {
                IpcRequest::Lock => {
                    state.pending_lock = true;
                    iced::Task::done(Message::DoLock)
                }
                IpcRequest::Quit => std::process::exit(0),
                _ => iced::Task::none(),
            },
            Message::SwitchWorkspace(id) => {
                if let Some(comp) = state.services.compositor.clone() {
                    let comp_clone = comp.clone();
                    return iced::Task::perform(
                        async move {
                            comp_clone
                                .switch_to_workspace(id)
                                .map_err(|e| e.to_string())
                        },
                        |res| {
                            if let Err(e) = res {
                                tracing::warn!("switch workspace failed: {e}");
                            }
                            Message::ShellEvent(())
                        },
                    );
                }
                iced::Task::none()
            }
            Message::FocusWindow(addr) => {
                if let Some(comp) = state.services.compositor.clone() {
                    let comp_clone = comp.clone();
                    let addr_clone = addr.clone();
                    return iced::Task::perform(
                        async move {
                            comp_clone
                                .focus_window(&addr_clone)
                                .map_err(|e| e.to_string())
                        },
                        |res| {
                            if let Err(e) = res {
                                tracing::warn!("focus window failed: {e}");
                            }
                            Message::ShellEvent(())
                        },
                    );
                }
                iced::Task::none()
            }
            Message::MediaPlayPause(_) | Message::TrayActivate(_) => iced::Task::none(),
            Message::LauncherInput(q) => {
                state.launcher.query = q.clone();
                let lower = q.to_lowercase();
                state.launcher.filtered = if lower.is_empty() {
                    state.launcher.apps.clone()
                } else {
                    state
                        .launcher
                        .apps
                        .iter()
                        .filter(|a| {
                            a.id.to_lowercase().contains(&lower)
                                || a.title.to_lowercase().contains(&lower)
                        })
                        .cloned()
                        .collect()
                };
                state.launcher.selected = 0;
                if state.launcher.mode == LauncherMode::Calculator {
                    let mut ctx = fend_core::Context::new();
                    match fend_core::evaluate(&q, &mut ctx) {
                        Ok(r) => state.launcher.calc_result = Some(r.get_main_result().to_string()),
                        Err(_) => state.launcher.calc_result = None,
                    }
                }
                iced::Task::none()
            }
            Message::LauncherMove(d) => {
                let len = state.launcher.filtered.len().max(1);
                let sel = state.launcher.selected as i32 + d;
                let sel = sel.rem_euclid(len as i32) as usize;
                state.launcher.selected = sel;
                iced::Task::none()
            }
            Message::LauncherEnter => {
                if let Some(app) = state
                    .launcher
                    .filtered
                    .get(state.launcher.selected)
                    .cloned()
                {
                    let _ = zex_launcher::apps::spawn_entry(
                        &app,
                        &state.config.interface.terminal.template,
                    );
                    for id in launcher_window_ids(state) {
                        state.windows.remove(&id);
                    }
                }
                iced::Task::none()
            }
            Message::LauncherEsc => {
                for id in launcher_window_ids(state) {
                    state.windows.remove(&id);
                }
                iced::Task::none()
            }
            Message::LauncherBack => {
                if !state.launcher.submenu.is_empty() {
                    state.launcher.submenu.pop();
                } else if state.launcher.query.is_empty() {
                    for id in launcher_window_ids(state) {
                        state.windows.remove(&id);
                    }
                } else {
                    state.launcher.query.clear();
                    state.launcher.filtered = state.launcher.apps.clone();
                    state.launcher.selected = 0;
                }
                iced::Task::none()
            }
            Message::LauncherMode(m) => {
                state.launcher.mode = m;
                state.launcher.selected = 0;
                iced::Task::none()
            }
            Message::LauncherNextMode => {
                let idx = ALL_MODES
                    .iter()
                    .position(|x| *x == state.launcher.mode)
                    .unwrap_or(0);
                state.launcher.mode = ALL_MODES[(idx + 1) % ALL_MODES.len()];
                state.launcher.selected = 0;
                iced::Task::none()
            }
            Message::LauncherPrevMode => {
                let idx = ALL_MODES
                    .iter()
                    .position(|x| *x == state.launcher.mode)
                    .unwrap_or(0);
                state.launcher.mode = ALL_MODES[(idx + ALL_MODES.len() - 1) % ALL_MODES.len()];
                state.launcher.selected = 0;
                iced::Task::none()
            }
            Message::LauncherSubmenuPush(s) => {
                state.launcher.submenu.push(s);
                iced::Task::none()
            }
            Message::LauncherSubmenuPop => {
                state.launcher.submenu.pop();
                iced::Task::none()
            }
            Message::SettingsTab(tab) => {
                state.settings.active_tab = tab;
                iced::Task::none()
            }
            Message::NetworkScan => iced::Task::batch(vec![
                iced::Task::perform(
                    async {
                        let conn = zex_services::networkmanager::session()
                            .await
                            .map_err(|e| e.to_string())?;
                        zex_services::networkmanager::snapshot(&conn)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::NetworkNmSnapshot,
                ),
                iced::Task::perform(
                    async {
                        let conn = zex_services::iwd::session()
                            .await
                            .map_err(|e| e.to_string())?;
                        zex_services::iwd::snapshot(&conn)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::NetworkIwdSnapshot,
                ),
            ]),
            Message::NetworkNmSnapshot(res) => {
                match res {
                    Ok(snap) => state.network_nm = Some(snap),
                    Err(e) => tracing::warn!("nm snapshot failed: {e}"),
                }
                iced::Task::none()
            }
            Message::NetworkIwdSnapshot(res) => {
                match res {
                    Ok(snap) => state.network_iwd = Some(snap),
                    Err(e) => tracing::warn!("iwd snapshot failed: {e}"),
                }
                iced::Task::none()
            }
            Message::BluetoothScan => iced::Task::perform(
                async {
                    let conn = zex_services::bluetooth::session()
                        .await
                        .map_err(|e| e.to_string())?;
                    zex_services::bluetooth::snapshot(&conn)
                        .await
                        .map_err(|e| e.to_string())
                },
                Message::BluetoothSnapshot,
            ),
            Message::BluetoothSnapshot(res) => {
                match res {
                    Ok(snap) => state.bluetooth = Some(snap),
                    Err(e) => tracing::warn!("bluetooth snapshot failed: {e}"),
                }
                iced::Task::none()
            }
            Message::ShellEvent(_) => iced::Task::none(),
            // Should only land here if TryInto<ExwlShellCustomActionWithId> failed to intercept it: means the action was silently dropped
            msg @ (Message::NewLayerShell(_, _)
            | Message::NewBaseWindow(_, _)
            | Message::DoLock
            | Message::DoUnlock
            | Message::RemoveWindow(_)) => {
                tracing::error!(
                    ?msg,
                    "system action reached update() instead of being intercepted"
                );
                iced::Task::none()
            }
            other => {
                tracing::trace!(?other, "unhandled message, ignoring");
                iced::Task::none()
            }
        }
    }

    fn view<'a>(
        &self,
        state: &'a State,
        window: IcedId,
    ) -> iced::Element<'a, Message, Theme, iced_wgpu::Renderer> {
        if let Some(ws) = state.windows.get(&window) {
            match &ws.kind {
                WindowKind::Bar { monitor, bar_id } => {
                    crate::windows::bar::view(*monitor, *bar_id, state)
                }
                WindowKind::Wallpaper { .. } => crate::windows::wallpaper::view(state),
                WindowKind::Lockscreen { .. } => crate::windows::lockscreen::view(state),
                WindowKind::PowerMenu => crate::windows::powermenu::view(state),
                WindowKind::Launcher => crate::windows::launcher::view(state),
                WindowKind::QuickCenter => crate::windows::quickcenter::view(state),
                WindowKind::Osd => crate::windows::osd::view(state),
                WindowKind::Notification { .. } => crate::windows::notifications::view(state),
                WindowKind::Corner { .. } => crate::windows::corners::view(state),
                WindowKind::Settings => crate::windows::settings::view(state),
            }
        } else {
            // No WindowState for this id: WindowCreated hasn't fired yet or never will
            tracing::warn!(?window, "view() called for an untracked window id");
            iced::widget::text("zex-shell").into()
        }
    }

    fn theme(&self, state: &State, _window: IcedId) -> Option<Theme> {
        Some(state.theme.clone())
    }

    fn subscription(&self, state: &State) -> iced::Subscription<Message> {
        use std::hash::{Hash, Hasher};
        use std::sync::Arc;

        struct RxWrapper<T>(Arc<flume::Receiver<T>>);
        impl<T> Hash for RxWrapper<T> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                Arc::as_ptr(&self.0).hash(state);
            }
        }
        impl<T> Clone for RxWrapper<T> {
            fn clone(&self) -> Self {
                Self(Arc::clone(&self.0))
            }
        }

        let shell = crate::services::shell::subscription();
        let _ = &state.services.recorder_tx;
        let _ = &state.pending_base_windows;
        let _ = WindowKind::all();
        let _ = crate::windows::bar::title(0, 0);
        let mut subs = vec![shell];
        if let Some(rx) = state.event_rx.clone() {
            let wrapper = RxWrapper(Arc::new(rx));
            subs.push(iced::Subscription::run_with(wrapper, |rx| {
                let rx = rx.0.clone();
                iced::stream::channel(
                    100,
                    move |mut output: iced::futures::channel::mpsc::Sender<Message>| {
                        let rx = rx.clone();
                        async move {
                            while let Ok(ev) = rx.recv_async().await {
                                let _ = output.send(Message::ServiceEvent(ev)).await;
                            }
                        }
                    },
                )
            }));
        }
        if let Some(rx) = state.ipc_rx.clone() {
            let wrapper = RxWrapper(Arc::new(rx));
            subs.push(iced::Subscription::run_with(wrapper, |rx| {
                let rx = rx.0.clone();
                iced::stream::channel(
                    100,
                    move |mut output: iced::futures::channel::mpsc::Sender<Message>| {
                        let rx = rx.clone();
                        async move {
                            while let Ok(req) = rx.recv_async().await {
                                let _ = output.send(Message::IpcRequest(req)).await;
                            }
                        }
                    },
                )
            }));
        }
        iced::Subscription::batch(subs)
    }

    fn settings(&self) -> iced::Settings {
        iced::Settings::default()
    }

    fn window(&self) -> Option<iced::window::Settings> {
        None
    }
}

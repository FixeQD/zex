//! Module layout engine

use zex_core::settings::{BarId, Locations, Modules, Visibility};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Module {
    Launcher,
    WindowInfo,
    Media,
    Workspaces,
    Tasks,
    RecordingIndicator,
    SystemInfoTray,
    Clock,
}

impl Module {
    pub const ALL: [Module; 8] = [
        Module::Launcher,
        Module::WindowInfo,
        Module::Media,
        Module::Workspaces,
        Module::Tasks,
        Module::RecordingIndicator,
        Module::SystemInfoTray,
        Module::Clock,
    ];

    /// Settings key / registry name of the module
    pub const fn name(self) -> &'static str {
        match self {
            Module::Launcher => "launcher",
            Module::WindowInfo => "window_info",
            Module::Media => "media",
            Module::Workspaces => "workspaces",
            Module::Tasks => "tasks",
            Module::RecordingIndicator => "recording_indicator",
            Module::SystemInfoTray => "systeminfotray",
            Module::Clock => "clock",
        }
    }
}

/// One of the three bar segments: left (0), center (1), right (2)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Left,
    Center,
    Right,
}

impl Area {
    pub const ALL: [Area; 3] = [Area::Left, Area::Center, Area::Right];

    pub fn from_location(location: u8) -> Option<Area> {
        match location {
            0 => Some(Area::Left),
            1 => Some(Area::Center),
            2 => Some(Area::Right),
            _ => None,
        }
    }

    pub const fn as_css_class(self) -> &'static str {
        match self {
            Area::Left => "left-widgets",
            Area::Center => "center-widgets",
            Area::Right => "right-widgets",
        }
    }
}

pub trait PerModule<T> {
    fn value(&self, module: Module) -> T;
}

macro_rules! impl_per_module {
    ($ty:ty, $field:ty, $($variant:ident => $prop:ident),* $(,)?) => {
        impl PerModule<$field> for $ty {
            fn value(&self, module: Module) -> $field {
                match module {
                    $(Module::$variant => self.$prop),*
                }
            }
        }
    };
}

macro_rules! impl_all_per_module {
    ($($ty:ty => $field:ty),* $(,)?) => {
        $(impl_per_module!($ty, $field,
            Launcher => launcher,
            WindowInfo => window_info,
            Media => media,
            Workspaces => workspaces,
            Tasks => tasks,
            RecordingIndicator => recording_indicator,
            SystemInfoTray => systeminfotray,
            Clock => clock
        );)*
    };
}
impl_all_per_module!(
    Locations => u8,
    Visibility => bool,
    BarId => u8,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub module: Module,
    pub area: Area,
    pub bar_id: u8,
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    placements: Vec<Placement>,
}

impl Layout {
    pub fn new(modules: &Modules) -> Self {
        let mut placements = Vec::with_capacity(Module::ALL.len());
        for module in Module::ALL {
            let location = modules.location.value(module);
            let Some(area) = Area::from_location(location) else {
                tracing::warn!(
                    "module {}: invalid location {location}, skipping",
                    module.name()
                );
                continue;
            };
            let bar_id = modules.bar_id.value(module);
            if bar_id > 1 {
                tracing::warn!(
                    "module {}: invalid bar id {bar_id}, skipping",
                    module.name()
                );
                continue;
            }
            placements.push(Placement {
                module,
                area,
                bar_id,
                visible: modules.visibility.value(module),
            });
        }
        Self { placements }
    }

    pub fn placements(&self) -> &[Placement] {
        &self.placements
    }

    pub fn for_bar(&self, bar_id: u8) -> impl Iterator<Item = Placement> + '_ {
        self.placements
            .iter()
            .copied()
            .filter(move |p| p.bar_id == bar_id)
    }

    pub fn bar_in_use(&self, bar_id: u8) -> bool {
        self.placements.iter().any(|p| p.bar_id == bar_id)
    }

    pub fn is_empty(&self) -> bool {
        self.placements.is_empty()
    }
}

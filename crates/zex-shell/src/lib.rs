//! Zex shell library target
//!
//! The shell is a binary crate, but the bar engine and the module widgets are
//! exposed here so integration tests in `tests/` can drive them without a
//! running compositor.

pub mod app;
pub mod bar;
pub mod font;
pub mod lockscreen;
pub mod services;
pub mod widgets;
pub mod windows;

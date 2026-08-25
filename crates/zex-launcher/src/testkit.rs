//! Shared test fixtures and factories for the launcher engine

use std::fs;
use std::path::{Path, PathBuf};

use crate::Item;
use crate::apps::AppInfo;

/// Write a minimal, valid `.desktop` file and return its path
pub fn make_entry(dir: &Path, name: &str) -> std::path::PathBuf {
    let id = name.to_lowercase().replace(' ', "-");
    let path = dir.join(format!("{id}.desktop"));
    fs::write(
        &path,
        format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name={name}\n\
             Exec={id} %u\n\
             Icon={id}\n\
             Categories=Network;WebBrowser;\n"
        ),
    )
    .unwrap();
    path
}

/// Write a `.desktop` file with arbitrary content and return its path
pub fn put_desktop(dir: &Path, filename: &str, body: &str) -> std::path::PathBuf {
    let path = dir.join(filename);
    fs::write(&path, body).unwrap();
    path
}

pub fn fake_app(id: &str, title: &str) -> AppInfo {
    AppInfo {
        id: id.into(),
        title: title.into(),
        command: id.into(),
        icon_name: None,
        icon_file: None,
        summary: None,
        tags: vec![],
        wants_terminal: false,
        actions: vec![],
        source: PathBuf::from("/tmp/apps").join(format!("{id}.desktop")),
    }
}

pub fn fake_item_app(id: &str, title: &str) -> Item {
    Item::App(fake_app(id, title))
}

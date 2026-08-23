use rust_embed::Embed;

#[derive(Embed)]
#[folder = "assets/fonts"]
struct Assets;

pub fn bytes() -> Option<Vec<u8>> {
    Assets::get("MaterialSymbolsOutlined.ttf").map(|f| f.data.to_vec())
}

pub fn family() -> iced::font::Family {
    iced::font::Family::Name("Material Symbols Outlined")
}

pub fn font() -> iced::Font {
    iced::Font {
        family: family(),
        ..Default::default()
    }
}

pub fn load() -> Option<std::borrow::Cow<'static, [u8]>> {
    Assets::get("MaterialSymbolsOutlined.ttf").map(|f| {
        let v: Vec<u8> = f.data.to_vec();
        std::borrow::Cow::Owned(v)
    })
}

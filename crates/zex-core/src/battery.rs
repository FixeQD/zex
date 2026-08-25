pub fn icon_name(charging: bool, percent: u8) -> &'static str {
    if charging {
        return "bolt";
    }
    match percent {
        100 => "battery_android_full",
        96..=99 => "battery_android_6",
        81..=95 => "battery_android_5",
        61..=80 => "battery_android_4",
        41..=60 => "battery_android_3",
        26..=40 => "battery_android_2",
        11..=25 => "battery_android_1",
        0..=10 => "battery_android_0",
        _ => "battery_android_question",
    }
}

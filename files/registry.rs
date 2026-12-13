//! Windows registry read helpers for Videocopilot Heat Distortion.

pub const APP_KEY: &str = "Software\\Videocopilot\\Videocopilot Heat Distortion";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videocopilot Heat Distortion";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videocopilot Heat Distortion") },
        RegValue { name: "Version",     value: String::from("v3.8.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videocopilot Heat Distortion") },
        RegValue { name: "Publisher",       value: String::from("Videocopilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videocopilot Heat Distortion\\uninstall.exe\"") },
    ]
}

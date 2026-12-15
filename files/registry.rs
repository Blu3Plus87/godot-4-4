//! Windows registry read helpers for Godot 4 4.

pub const APP_KEY: &str = "Software\\Godot\\Godot 4 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Godot 4 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Godot 4 4") },
        RegValue { name: "Version",     value: String::from("v3.9.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Godot 4 4") },
        RegValue { name: "Publisher",       value: String::from("Godot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Godot 4 4\\uninstall.exe\"") },
    ]
}

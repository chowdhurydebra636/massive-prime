//! Windows registry read helpers for Massive Prime.

pub const APP_KEY: &str = "Software\\Massive\\Massive Prime";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Massive Prime";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Massive Prime") },
        RegValue { name: "Version",     value: String::from("v4.4.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Massive Prime") },
        RegValue { name: "Publisher",       value: String::from("Massive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Massive Prime\\uninstall.exe\"") },
    ]
}

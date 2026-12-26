//! Windows registry read helpers for Snagit 2025 Mac.

pub const APP_KEY: &str = "Software\\Snagit\\Snagit 2025 Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Snagit 2025 Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Snagit 2025 Mac") },
        RegValue { name: "Version",     value: String::from("v3.2.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Snagit 2025 Mac") },
        RegValue { name: "Publisher",       value: String::from("Snagit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Snagit 2025 Mac\\uninstall.exe\"") },
    ]
}

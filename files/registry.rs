//! Windows registry read helpers for Tabnine Pro 2026.

pub const APP_KEY: &str = "Software\\Tabnine\\Tabnine Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabnine Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tabnine Pro 2026") },
        RegValue { name: "Version",     value: String::from("v2.8.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tabnine Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Tabnine") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tabnine Pro 2026\\uninstall.exe\"") },
    ]
}

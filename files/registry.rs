//! Windows registry read helpers for Altair Hyperworks 2024.

pub const APP_KEY: &str = "Software\\Altair\\Altair Hyperworks 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Altair Hyperworks 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Altair Hyperworks 2024") },
        RegValue { name: "Version",     value: String::from("v3.9.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Altair Hyperworks 2024") },
        RegValue { name: "Publisher",       value: String::from("Altair") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Altair Hyperworks 2024\\uninstall.exe\"") },
    ]
}

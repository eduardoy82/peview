//! Windows registry read helpers for Peview.

pub const APP_KEY: &str = "Software\\Peview\\Peview";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Peview";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Peview") },
        RegValue { name: "Version",     value: String::from("v2.7.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Peview") },
        RegValue { name: "Publisher",       value: String::from("Peview") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Peview\\uninstall.exe\"") },
    ]
}

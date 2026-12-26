//! Windows registry read helpers for Fontbase Portable.

pub const APP_KEY: &str = "Software\\Fontbase\\Fontbase Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontbase Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontbase Portable") },
        RegValue { name: "Version",     value: String::from("v3.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontbase Portable") },
        RegValue { name: "Publisher",       value: String::from("Fontbase") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontbase Portable\\uninstall.exe\"") },
    ]
}

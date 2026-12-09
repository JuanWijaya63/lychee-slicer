//! Windows registry read helpers for Lychee Slicer.

pub const APP_KEY: &str = "Software\\Lychee\\Lychee Slicer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lychee Slicer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lychee Slicer") },
        RegValue { name: "Version",     value: String::from("v1.9.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lychee Slicer") },
        RegValue { name: "Publisher",       value: String::from("Lychee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lychee Slicer\\uninstall.exe\"") },
    ]
}

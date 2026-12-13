//! Windows registry read helpers for Msab Xry.

pub const APP_KEY: &str = "Software\\Msab\\Msab Xry";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Msab Xry";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Msab Xry") },
        RegValue { name: "Version",     value: String::from("v4.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Msab Xry") },
        RegValue { name: "Publisher",       value: String::from("Msab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Msab Xry\\uninstall.exe\"") },
    ]
}

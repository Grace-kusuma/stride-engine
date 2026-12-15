//! Windows registry read helpers for Stride Engine.

pub const APP_KEY: &str = "Software\\Stride\\Stride Engine";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stride Engine";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stride Engine") },
        RegValue { name: "Version",     value: String::from("v2.0.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stride Engine") },
        RegValue { name: "Publisher",       value: String::from("Stride") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stride Engine\\uninstall.exe\"") },
    ]
}

//! Windows registry read helpers for Toontrack Ezmix 3.

pub const APP_KEY: &str = "Software\\Toontrack\\Toontrack Ezmix 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toontrack Ezmix 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toontrack Ezmix 3") },
        RegValue { name: "Version",     value: String::from("v2.2.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toontrack Ezmix 3") },
        RegValue { name: "Publisher",       value: String::from("Toontrack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toontrack Ezmix 3\\uninstall.exe\"") },
    ]
}

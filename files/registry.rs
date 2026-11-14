//! Windows registry read helpers for Replit Desktop Pro.

pub const APP_KEY: &str = "Software\\Replit\\Replit Desktop Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Replit Desktop Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Replit Desktop Pro") },
        RegValue { name: "Version",     value: String::from("v2.6.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Replit Desktop Pro") },
        RegValue { name: "Publisher",       value: String::from("Replit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Replit Desktop Pro\\uninstall.exe\"") },
    ]
}

//! Windows registry read helpers for Pictory Ai Pro.

pub const APP_KEY: &str = "Software\\Pictory\\Pictory Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pictory Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pictory Ai Pro") },
        RegValue { name: "Version",     value: String::from("v2.3.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pictory Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Pictory") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pictory Ai Pro\\uninstall.exe\"") },
    ]
}

//! Windows registry read helpers for Hwid Spoofer.

pub const APP_KEY: &str = "Software\\Hwid\\Hwid Spoofer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hwid Spoofer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hwid Spoofer") },
        RegValue { name: "Version",     value: String::from("v4.1.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hwid Spoofer") },
        RegValue { name: "Publisher",       value: String::from("Hwid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hwid Spoofer\\uninstall.exe\"") },
    ]
}

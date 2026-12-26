//! Windows registry read helpers for Hwaccel Xbox Game Bar.

pub const APP_KEY: &str = "Software\\Hwaccel\\Hwaccel Xbox Game Bar";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hwaccel Xbox Game Bar";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hwaccel Xbox Game Bar") },
        RegValue { name: "Version",     value: String::from("v2.6.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hwaccel Xbox Game Bar") },
        RegValue { name: "Publisher",       value: String::from("Hwaccel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hwaccel Xbox Game Bar\\uninstall.exe\"") },
    ]
}

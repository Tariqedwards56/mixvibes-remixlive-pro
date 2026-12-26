//! Windows registry read helpers for Mixvibes Remixlive Pro.

pub const APP_KEY: &str = "Software\\Mixvibes\\Mixvibes Remixlive Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mixvibes Remixlive Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mixvibes Remixlive Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mixvibes Remixlive Pro") },
        RegValue { name: "Publisher",       value: String::from("Mixvibes") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mixvibes Remixlive Pro\\uninstall.exe\"") },
    ]
}

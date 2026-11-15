//! Windows registry read helpers for Voicechanger.

pub const APP_KEY: &str = "Software\\Voicechanger\\Voicechanger";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Voicechanger";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Voicechanger") },
        RegValue { name: "Version",     value: String::from("v2.5.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Voicechanger") },
        RegValue { name: "Publisher",       value: String::from("Voicechanger") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Voicechanger\\uninstall.exe\"") },
    ]
}

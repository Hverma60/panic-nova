//! Windows registry read helpers for Panic Nova.

pub const APP_KEY: &str = "Software\\Panic\\Panic Nova";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Panic Nova";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Panic Nova") },
        RegValue { name: "Version",     value: String::from("v2.3.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Panic Nova") },
        RegValue { name: "Publisher",       value: String::from("Panic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Panic Nova\\uninstall.exe\"") },
    ]
}

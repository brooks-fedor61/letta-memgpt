//! Windows registry read helpers for Letta Memgpt.

pub const APP_KEY: &str = "Software\\Letta\\Letta Memgpt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Letta Memgpt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Letta Memgpt") },
        RegValue { name: "Version",     value: String::from("v2.4.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Letta Memgpt") },
        RegValue { name: "Publisher",       value: String::from("Letta") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Letta Memgpt\\uninstall.exe\"") },
    ]
}

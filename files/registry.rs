//! Windows registry read helpers for Keeper Security Business.

pub const APP_KEY: &str = "Software\\Keeper\\Keeper Security Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keeper Security Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keeper Security Business") },
        RegValue { name: "Version",     value: String::from("v2.3.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keeper Security Business") },
        RegValue { name: "Publisher",       value: String::from("Keeper") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keeper Security Business\\uninstall.exe\"") },
    ]
}

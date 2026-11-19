//! Windows registry read helpers for Quest Foglight Db.

pub const APP_KEY: &str = "Software\\Quest\\Quest Foglight Db";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quest Foglight Db";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quest Foglight Db") },
        RegValue { name: "Version",     value: String::from("v3.6.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quest Foglight Db") },
        RegValue { name: "Publisher",       value: String::from("Quest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quest Foglight Db\\uninstall.exe\"") },
    ]
}

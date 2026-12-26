//! Windows registry read helpers for Soundiron Rogue Choir.

pub const APP_KEY: &str = "Software\\Soundiron\\Soundiron Rogue Choir";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundiron Rogue Choir";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundiron Rogue Choir") },
        RegValue { name: "Version",     value: String::from("v3.2.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundiron Rogue Choir") },
        RegValue { name: "Publisher",       value: String::from("Soundiron") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundiron Rogue Choir\\uninstall.exe\"") },
    ]
}

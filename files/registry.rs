//! Windows registry read helpers for Nmap 7 Pro.

pub const APP_KEY: &str = "Software\\Nmap\\Nmap 7 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nmap 7 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nmap 7 Pro") },
        RegValue { name: "Version",     value: String::from("v1.7.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nmap 7 Pro") },
        RegValue { name: "Publisher",       value: String::from("Nmap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nmap 7 Pro\\uninstall.exe\"") },
    ]
}

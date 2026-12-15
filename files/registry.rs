//! Windows registry read helpers for Vienna Symphonic Library Bbo Prometheus.

pub const APP_KEY: &str = "Software\\Vienna\\Vienna Symphonic Library Bbo Prometheus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vienna Symphonic Library Bbo Prometheus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vienna Symphonic Library Bbo Prometheus") },
        RegValue { name: "Version",     value: String::from("v2.8.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vienna Symphonic Library Bbo Prometheus") },
        RegValue { name: "Publisher",       value: String::from("Vienna") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vienna Symphonic Library Bbo Prometheus\\uninstall.exe\"") },
    ]
}

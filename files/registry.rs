//! Windows registry read helpers for Steinberg Wavelab Pro.

pub const APP_KEY: &str = "Software\\Steinberg\\Steinberg Wavelab Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steinberg Wavelab Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steinberg Wavelab Pro") },
        RegValue { name: "Version",     value: String::from("v3.4.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steinberg Wavelab Pro") },
        RegValue { name: "Publisher",       value: String::from("Steinberg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steinberg Wavelab Pro\\uninstall.exe\"") },
    ]
}

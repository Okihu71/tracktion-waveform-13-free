//! Windows registry read helpers for Tracktion Waveform 13 Free.

pub const APP_KEY: &str = "Software\\Tracktion\\Tracktion Waveform 13 Free";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tracktion Waveform 13 Free";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tracktion Waveform 13 Free") },
        RegValue { name: "Version",     value: String::from("v2.7.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tracktion Waveform 13 Free") },
        RegValue { name: "Publisher",       value: String::from("Tracktion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tracktion Waveform 13 Free\\uninstall.exe\"") },
    ]
}

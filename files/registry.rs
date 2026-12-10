//! Windows registry read helpers for Tracktion Outersect.

pub const APP_KEY: &str = "Software\\Tracktion\\Tracktion Outersect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tracktion Outersect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tracktion Outersect") },
        RegValue { name: "Version",     value: String::from("v2.0.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tracktion Outersect") },
        RegValue { name: "Publisher",       value: String::from("Tracktion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tracktion Outersect\\uninstall.exe\"") },
    ]
}

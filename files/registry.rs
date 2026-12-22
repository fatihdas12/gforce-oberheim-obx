//! Windows registry read helpers for Gforce Oberheim Obx.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce Oberheim Obx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce Oberheim Obx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce Oberheim Obx") },
        RegValue { name: "Version",     value: String::from("v4.9.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce Oberheim Obx") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce Oberheim Obx\\uninstall.exe\"") },
    ]
}

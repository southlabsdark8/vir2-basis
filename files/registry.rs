//! Windows registry read helpers for Vir2 Basis.

pub const APP_KEY: &str = "Software\\Vir2\\Vir2 Basis";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vir2 Basis";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vir2 Basis") },
        RegValue { name: "Version",     value: String::from("v3.4.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vir2 Basis") },
        RegValue { name: "Publisher",       value: String::from("Vir2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vir2 Basis\\uninstall.exe\"") },
    ]
}

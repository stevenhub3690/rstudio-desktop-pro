//! Windows registry read helpers for Rstudio Desktop Pro.

pub const APP_KEY: &str = "Software\\Rstudio\\Rstudio Desktop Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rstudio Desktop Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rstudio Desktop Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rstudio Desktop Pro") },
        RegValue { name: "Publisher",       value: String::from("Rstudio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rstudio Desktop Pro\\uninstall.exe\"") },
    ]
}

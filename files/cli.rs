//! Minimal command-line interface for the Ujam Virtual Guitarist Iron 2 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Ujam Virtual Guitarist Iron 2 v1.8.15 - Windows helper\n\
     \n\
     USAGE:\n\
         ujam-virtual-guitarist-iron-2-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Ujam Virtual Guitarist Iron 2\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Ujam Virtual Guitarist Iron 2 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}

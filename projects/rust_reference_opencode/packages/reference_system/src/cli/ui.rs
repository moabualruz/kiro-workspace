use std::io::{self, Write};
use std::sync::Mutex;
use crate::util::error::NamedError;

pub mod UI {
    use super::*;

    const LOGO: [[&str; 2]; 4] = [
        ["                   ", "             ▄     "],
        ["█▀▀█ █▀▀█ █▀▀█ █▀▀▄ ", "█▀▀▀ █▀▀█ █▀▀█ █▀▀█"],
        ["█░░█ █░░█ █▀▀▀ █░░█ ", "█░░░ █░░█ █░░█ █▀▀▀"],
        ["▀▀▀▀ █▀▀▀ ▀▀▀▀ ▀  ▀ ", "▀▀▀▀ ▀▀▀▀ ▀▀▀▀ ▀▀▀▀"],
    ];

    pub struct CancelledError;

    impl std::fmt::Display for CancelledError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "UI operation cancelled")
        }
    }

    impl std::error::Error for CancelledError {}

    pub mod Style {
        pub const TEXT_HIGHLIGHT: &str = "\x1b[96m";
        pub const TEXT_HIGHLIGHT_BOLD: &str = "\x1b[96m\x1b[1m";
        pub const TEXT_DIM: &str = "\x1b[90m";
        pub const TEXT_DIM_BOLD: &str = "\x1b[90m\x1b[1m";
        pub const TEXT_NORMAL: &str = "\x1b[0m";
        pub const TEXT_NORMAL_BOLD: &str = "\x1b[1m";
        pub const TEXT_WARNING: &str = "\x1b[93m";
        pub const TEXT_WARNING_BOLD: &str = "\x1b[93m\x1b[1m";
        pub const TEXT_DANGER: &str = "\x1b[91m";
        pub const TEXT_DANGER_BOLD: &str = "\x1b[91m\x1b[1m";
        pub const TEXT_SUCCESS: &str = "\x1b[92m";
        pub const TEXT_SUCCESS_BOLD: &str = "\x1b[92m\x1b[1m";
        pub const TEXT_INFO: &str = "\x1b[94m";
        pub const TEXT_INFO_BOLD: &str = "\x1b[94m\x1b[1m";
    }

    static BLANK: Mutex<bool> = Mutex::new(false);

    pub fn println(messages: &[&str]) {
        print(messages);
        let mut stderr = io::stderr();
        writeln!(stderr).unwrap();
    }

    pub fn print(messages: &[&str]) {
        *BLANK.lock().unwrap() = false;
        let mut stderr = io::stderr();
        write!(stderr, "{}", messages.join(" ")).unwrap();
    }

    pub fn empty() {
        let mut blank = BLANK.lock().unwrap();
        if *blank {
            return;
        }
        println(&[&format!("{}{}", "", Style::TEXT_NORMAL)]);
        *blank = true;
    }

    pub fn logo(pad: Option<&str>) -> String {
        let mut result = String::new();
        for row in LOGO.iter() {
            if let Some(p) = pad {
                result.push_str(p);
            }
            // ANSI gray color
            result.push_str("\x1b[90m");
            result.push_str(row[0]);
            result.push_str("\x1b[0m");
            result.push_str(row[1]);
            result.push('\n');
        }
        result.trim_end().to_string()
    }

    pub async fn input(prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        print(&[prompt]);
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        Ok(input.trim().to_string())
    }

    pub fn error(message: &str) {
        println(&[&format!("{}{}Error: {}{}", Style::TEXT_DANGER_BOLD, Style::TEXT_NORMAL, message)]);
    }

    pub fn markdown(text: &str) -> String {
        text.to_string()
    }
}

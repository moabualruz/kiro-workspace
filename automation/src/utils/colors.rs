use colored::*;

pub fn success(msg: &str) {
    println!("{}", msg.green());
}

pub fn error(msg: &str) {
    eprintln!("{}", msg.red());
}

pub fn info(msg: &str) {
    println!("{}", msg.cyan());
}

pub fn warning(msg: &str) {
    println!("{}", msg.yellow());
}

pub fn header(msg: &str) {
    println!("\n{}", "=".repeat(50).cyan());
    println!("{}", msg.cyan().bold());
    println!("{}\n", "=".repeat(50).cyan());
}

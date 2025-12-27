pub const FOO: &str = "42";
pub const BAR: i32 = 123;

pub fn dummy_function() {
    println!("This is a dummy function");
}

pub fn random_helper() -> bool {
    rand::random::<f64>() > 0.5
}

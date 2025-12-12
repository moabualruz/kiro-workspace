# Security Best Practices in Rust

## Overview

Rust's type system and memory safety guarantees provide a strong foundation for secure code, but security requires more than just memory safety. This guide covers secure string handling, input validation, secret management, cryptography, and common vulnerabilities. Rust prevents entire classes of bugs at compile time, but developers must still apply security best practices.

## Key Concepts

- **Zeroization**: Overwriting sensitive data in memory before deallocation
- **Secret Types**: Type-level enforcement of sensitive data handling
- **Input Validation**: Ensuring untrusted input meets expected constraints
- **Cryptography**: Using proven algorithms and libraries correctly
- **Injection Attacks**: Preventing malicious input from being interpreted as code
- **Timing Attacks**: Preventing attackers from inferring information from execution time
- **Dependency Security**: Managing vulnerabilities in dependencies

## Secure String Handling

### Using Zeroize for Sensitive Data

The `zeroize` crate overwrites sensitive data in memory:

```rust
use zeroize::Zeroize;

fn handle_password(password: &str) {
    let mut sensitive = password.to_string();
    
    // Use the password
    authenticate(&sensitive);
    
    // Zeroize before dropping
    sensitive.zeroize();
    // Memory is overwritten with zeros
}
```

### Using Secrecy for Type-Level Secrets

The `secrecy` crate provides type-level enforcement:

```rust
use secrecy::{Secret, SecretString, ExposeSecret};

fn store_api_key(key: &str) {
    let secret_key: Secret<String> = Secret::new(key.to_string());
    
    // Can't accidentally log the secret
    // println!("{:?}", secret_key);  // Compile error!
    
    // Must explicitly expose to use
    let exposed = secret_key.expose_secret();
    make_api_call(exposed);
    
    // Automatically zeroized when dropped
}
```

### Avoiding Sensitive Data in Logs

```rust
// ❌ Never log sensitive data
fn login(username: &str, password: &str) {
    log::info!("User {} logging in with password {}", username, password);
}

// ✅ Log only non-sensitive information
fn login(username: &str, password: &str) {
    log::info!("User {} attempting login", username);
    
    if authenticate(username, password) {
        log::info!("User {} logged in successfully", username);
    } else {
        log::warn!("Failed login attempt for user {}", username);
    }
}
```

### Clearing Sensitive Data

```rust
use zeroize::Zeroize;

fn process_credit_card(card_number: &str) {
    let mut card = card_number.to_string();
    
    // Process the card
    charge_card(&card);
    
    // Clear before dropping
    card.zeroize();
}

// For arrays
fn process_key(key: &[u8]) {
    let mut key_copy = key.to_vec();
    
    // Use the key
    encrypt(&key_copy);
    
    // Clear the copy
    key_copy.zeroize();
}
```

## Input Validation

### Type-Driven Validation

Use Rust's type system to enforce validation:

```rust
// ✅ Newtype pattern for validated input
#[derive(Clone, Debug)]
pub struct Email(String);

impl Email {
    pub fn new(email: &str) -> Result<Self, String> {
        if email.contains('@') && email.len() > 5 {
            Ok(Email(email.to_string()))
        } else {
            Err("Invalid email format".to_string())
        }
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// Now the type system ensures only valid emails are used
fn send_email(to: Email) {
    println!("Sending to: {}", to.as_str());
}
```

### Using Validator Crate

```rust
use validator::{Validate, ValidationError};

#[derive(Validate)]
struct User {
    #[validate(email)]
    email: String,
    
    #[validate(length(min = 8))]
    password: String,
    
    #[validate(range(min = 18, max = 120))]
    age: u32,
}

fn create_user(user: User) -> Result<(), validator::ValidationErrors> {
    user.validate()?;
    // User is validated
    Ok(())
}
```

### Whitelist Approach

```rust
// ❌ Blacklist approach (dangerous)
fn is_safe_command(cmd: &str) -> bool {
    !cmd.contains("rm") && !cmd.contains("dd") && !cmd.contains("format")
}

// ✅ Whitelist approach (safer)
fn is_safe_command(cmd: &str) -> bool {
    matches!(cmd, "ls" | "cat" | "grep" | "find")
}
```

### Regex Validation

```rust
use regex::Regex;

fn validate_phone(phone: &str) -> bool {
    let re = Regex::new(r"^\+?1?\d{9,15}$").unwrap();
    re.is_match(phone)
}

fn validate_username(username: &str) -> bool {
    let re = Regex::new(r"^[a-zA-Z0-9_]{3,20}$").unwrap();
    re.is_match(username)
}
```

## Secret Management

### Environment Variables

```rust
use std::env;

fn get_database_url() -> Result<String, env::VarError> {
    env::var("DATABASE_URL")
}

fn main() {
    match get_database_url() {
        Ok(url) => {
            // Use the URL
            connect_to_database(&url);
        }
        Err(_) => {
            eprintln!("DATABASE_URL environment variable not set");
            std::process::exit(1);
        }
    }
}
```

### Configuration Files (Not in Version Control)

```rust
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
struct Config {
    database_url: String,
    api_key: String,
    secret_key: String,
}

fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    let config_str = fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&config_str)?;
    Ok(config)
}
```

### Secret Rotation

```rust
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

struct RotatingSecret {
    current: Arc<RwLock<String>>,
    last_rotation: Arc<RwLock<Instant>>,
    rotation_interval: Duration,
}

impl RotatingSecret {
    fn new(initial: String, interval: Duration) -> Self {
        Self {
            current: Arc::new(RwLock::new(initial)),
            last_rotation: Arc::new(RwLock::new(Instant::now())),
            rotation_interval: interval,
        }
    }
    
    fn get(&self) -> String {
        let mut last = self.last_rotation.write().unwrap();
        if last.elapsed() > self.rotation_interval {
            let mut current = self.current.write().unwrap();
            *current = generate_new_secret();
            *last = Instant::now();
        }
        self.current.read().unwrap().clone()
    }
}

fn generate_new_secret() -> String {
    // Generate new secret
    "new_secret".to_string()
}
```

## Cryptography

### Using Ring for Cryptographic Operations

```rust
use ring::digest;

fn hash_password(password: &str) -> Vec<u8> {
    let digest_value = digest::digest(&digest::SHA256, password.as_bytes());
    digest_value.as_ref().to_vec()
}

fn verify_password(password: &str, hash: &[u8]) -> bool {
    let computed_hash = hash_password(password);
    // Use constant-time comparison
    ring::constant_time::verify_slices_are_equal(&computed_hash, hash).is_ok()
}
```

### Using Argon2 for Password Hashing

```rust
use argon2::{Argon2, PasswordHasher, PasswordHash, PasswordVerifier};
use argon2::password_hash::SaltString;
use rand::thread_rng;

fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(thread_rng());
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(password_hash.to_string())
}

fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();
    Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
}
```

### Using Rustls for TLS

```rust
use rustls::{ClientConfig, ServerConfig};
use std::sync::Arc;

fn create_client_config() -> Result<ClientConfig, Box<dyn std::error::Error>> {
    let root_store = rustls::RootCertStore::empty();
    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    Ok(config)
}
```

### Constant-Time Comparison

```rust
use ring::constant_time;

fn verify_token(provided: &[u8], expected: &[u8]) -> bool {
    constant_time::verify_slices_are_equal(provided, expected).is_ok()
}

// ❌ Vulnerable to timing attacks
fn verify_token_unsafe(provided: &str, expected: &str) -> bool {
    provided == expected  // Exits early on mismatch
}
```

## Common Vulnerabilities

### SQL Injection Prevention

```rust
// ❌ Vulnerable to SQL injection
fn find_user_unsafe(db: &Connection, username: &str) -> Result<User> {
    let query = format!("SELECT * FROM users WHERE username = '{}'", username);
    db.query_row(&query, [], |row| {
        Ok(User { name: row.get(0)? })
    })
}

// ✅ Safe with parameterized queries
fn find_user(db: &Connection, username: &str) -> Result<User> {
    db.query_row(
        "SELECT * FROM users WHERE username = ?1",
        [username],
        |row| {
            Ok(User { name: row.get(0)? })
        }
    )
}
```

### XSS Prevention

```rust
// ❌ Vulnerable to XSS
fn render_comment_unsafe(comment: &str) -> String {
    format!("<div>{}</div>", comment)
}

// ✅ Escape HTML
fn render_comment(comment: &str) -> String {
    let escaped = html_escape::encode_text(comment);
    format!("<div>{}</div>", escaped)
}
```

### CSRF Protection

```rust
use rand::Rng;

fn generate_csrf_token() -> String {
    let mut rng = rand::thread_rng();
    let token: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
    hex::encode(token)
}

fn verify_csrf_token(provided: &str, session_token: &str) -> bool {
    // Use constant-time comparison
    ring::constant_time::verify_slices_are_equal(
        provided.as_bytes(),
        session_token.as_bytes()
    ).is_ok()
}
```

### Command Injection Prevention

```rust
use std::process::Command;

// ❌ Vulnerable to command injection
fn run_command_unsafe(user_input: &str) {
    Command::new("sh")
        .arg("-c")
        .arg(format!("echo {}", user_input))  // Dangerous!
        .output()
        .unwrap();
}

// ✅ Safe - pass arguments separately
fn run_command(user_input: &str) {
    Command::new("echo")
        .arg(user_input)  // Passed as argument, not shell code
        .output()
        .unwrap();
}
```

## Dependency Security

### Scanning for Vulnerabilities

```bash
# Install cargo-audit
cargo install cargo-audit

# Scan for known vulnerabilities
cargo audit

# Fix vulnerabilities
cargo audit fix
```

### Using Cargo-Deny

```toml
# Cargo.deny.toml
[advisories]
vulnerability = "deny"
unmaintained = "warn"
unsound = "warn"

[licenses]
allow = ["MIT", "Apache-2.0"]
deny = ["GPL-3.0"]

[bans]
multiple-versions = "warn"
```

### Minimizing Dependencies

```toml
# ❌ Too many dependencies
[dependencies]
serde = "1.0"
tokio = "1.0"
reqwest = "0.11"
hyper = "0.14"
# ... 50 more dependencies

# ✅ Minimal dependencies
[dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
```

## Security Checklist

- [ ] Use `zeroize` for sensitive data
- [ ] Use `secrecy` for type-level secrets
- [ ] Never log sensitive information
- [ ] Validate all untrusted input
- [ ] Use whitelist approach for validation
- [ ] Store secrets in environment variables
- [ ] Use parameterized queries for databases
- [ ] Escape output for HTML/XML
- [ ] Use constant-time comparison for tokens
- [ ] Implement CSRF protection
- [ ] Prevent command injection
- [ ] Scan dependencies with `cargo-audit`
- [ ] Keep dependencies up to date
- [ ] Use HTTPS/TLS for all network communication
- [ ] Implement rate limiting
- [ ] Log security events
- [ ] Review error messages (don't leak information)
- [ ] Use strong password hashing (Argon2)

## Common Pitfalls

- ❌ **Logging Secrets**: Never log passwords, tokens, or API keys
- ❌ **String Comparison for Tokens**: Use constant-time comparison
- ❌ **Weak Password Hashing**: Use Argon2, not SHA256
- ❌ **Trusting User Input**: Always validate
- ❌ **Hardcoded Secrets**: Use environment variables
- ❌ **Ignoring Dependency Vulnerabilities**: Run `cargo audit` regularly
- ❌ **SQL Injection**: Always use parameterized queries
- ❌ **Not Clearing Sensitive Data**: Use `zeroize`

## Related Topics

- [Error Handling](./error-handling.md) - Secure error messages
- [Modular Design](./modular-design.md) - Security boundaries
- [Testing Strategies](../testing/rust/property-based-testing.md) - Security testing
- [Performance Optimization](./performance-optimization.md) - Timing attack prevention


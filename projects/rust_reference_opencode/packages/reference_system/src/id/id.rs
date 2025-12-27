use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use rand::Rng;

pub mod identifier {
    use super::*;

    static PREFIXES: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert("session", "ses");
        map.insert("message", "msg");
        map.insert("permission", "per");
        map.insert("user", "usr");
        map.insert("part", "prt");
        map.insert("pty", "pty");
        map
    });

    const LENGTH: usize = 26;

    // State for monotonic ID generation
    static LAST_TIMESTAMP: Lazy<Mutex<u64>> = Lazy::new(|| Mutex::new(0));
    static COUNTER: Lazy<Mutex<u32>> = Lazy::new(|| Mutex::new(0));

    pub fn ascending(prefix: &str, given: Option<&str>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        generate_id(prefix, false, given)
    }

    pub fn descending(prefix: &str, given: Option<&str>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        generate_id(prefix, true, given)
    }

    fn generate_id(prefix: &str, descending: bool, given: Option<&str>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(given_id) = given {
            let expected_prefix = PREFIXES.get(prefix)
                .ok_or_else(|| format!("Unknown prefix: {}", prefix))?;

            if !given_id.starts_with(expected_prefix) {
                return Err(format!("ID {} does not start with {}", given_id, expected_prefix).into());
            }
            return Ok(given_id.to_string());
        }

        create(prefix, descending, None)
    }

    fn random_base62(length: usize) -> String {
        const CHARS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        let mut rng = rand::thread_rng();
        let mut result = String::with_capacity(length);

        for _ in 0..length {
            let idx = rng.gen_range(0..62);
            result.push(CHARS[idx] as char);
        }

        result
    }

    pub fn create(prefix: &str, descending: bool, timestamp: Option<u64>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let current_timestamp = timestamp.unwrap_or_else(|| std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64);

        let expected_prefix = PREFIXES.get(prefix)
            .ok_or_else(|| format!("Unknown prefix: {}", prefix))?;

        // Update monotonic counter
        {
            let mut last_ts = LAST_TIMESTAMP.lock().unwrap();
            let mut counter = COUNTER.lock().unwrap();

            if current_timestamp != *last_ts {
                *last_ts = current_timestamp;
                *counter = 0;
            }
            *counter += 1;

            let mut now = (current_timestamp as u128) * 0x1000u128 + (*counter as u128);

            if descending {
                now = !now;
            }

            // Convert to 6 bytes
            let mut time_bytes = [0u8; 6];
            for i in 0..6 {
                time_bytes[i] = ((now >> (40 - 8 * i)) & 0xff) as u8;
            }

            let hex_part = hex::encode(time_bytes);
            let random_part = random_base62(LENGTH - 12);

            Ok(format!("{}_{}{}", expected_prefix, hex_part, random_part))
        }
    }
}

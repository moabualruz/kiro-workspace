use std::sync::Mutex;
use rand::Rng;

pub mod Identifier {
    const LENGTH: usize = 26;
    const CHARS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

    // State for monotonic ID generation
    static STATE: Mutex<(u64, u64)> = Mutex::new((0, 0));

    pub fn ascending() -> String {
        create(false, None)
    }

    pub fn descending() -> String {
        create(true, None)
    }

    fn random_base62(length: usize) -> String {
        let mut rng = rand::thread_rng();
        let mut result = String::with_capacity(length);

        for _ in 0..length {
            let byte = rng.gen::<u8>();
            let index = (byte % 62) as usize;
            result.push(CHARS.chars().nth(index).unwrap());
        }

        result
    }

    pub fn create(descending: bool, timestamp: Option<u64>) -> String {
        let current_timestamp = timestamp.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
        });

        let mut state = STATE.lock().unwrap();
        let (mut last_timestamp, mut counter) = *state;

        if current_timestamp != last_timestamp {
            last_timestamp = current_timestamp;
            counter = 0;
        }
        counter += 1;

        *state = (last_timestamp, counter);

        let mut now = (current_timestamp as u128) * (0x1000u128) + (counter as u128);

        if descending {
            now = !now;
        }

        let mut time_bytes = [0u8; 6];
        for i in 0..6 {
            time_bytes[i] = ((now >> (40 - 8 * i)) & 0xff) as u8;
        }

        let hex_time = hex::encode(time_bytes);
        let random_part = random_base62(LENGTH - 12);

        format!("{}{}", hex_time, random_part)
    }
}

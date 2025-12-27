use chrono::{DateTime, Local, TimeZone};

pub mod Locale {
    pub fn titlecase(s: &str) -> String {
        s.split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }

    pub fn time(input: i64) -> String {
        let dt: DateTime<Local> = Local.timestamp_millis(input);
        dt.format("%I:%M %p").to_string()
    }

    pub fn datetime(input: i64) -> String {
        let dt: DateTime<Local> = Local.timestamp_millis(input);
        let time_str = time(input);
        let date_str = dt.format("%m/%d/%Y").to_string();
        format!("{} · {}", time_str, date_str)
    }

    pub fn today_time_or_date_time(input: i64) -> String {
        let dt: DateTime<Local> = Local.timestamp_millis(input);
        let now: DateTime<Local> = Local::now();

        let is_today = dt.date_naive() == now.date_naive();

        if is_today {
            time(input)
        } else {
            datetime(input)
        }
    }

    pub fn number(num: f64) -> String {
        if num >= 1_000_000.0 {
            format!("{:.1}M", num / 1_000_000.0)
        } else if num >= 1_000.0 {
            format!("{:.1}K", num / 1_000.0)
        } else {
            num.to_string()
        }
    }

    pub fn duration(input: u64) -> String {
        if input < 1000 {
            format!("{}ms", input)
        } else if input < 60000 {
            format!("{:.1}s", input as f64 / 1000.0)
        } else if input < 3600000 {
            let minutes = input / 60000;
            let seconds = (input % 60000) / 1000;
            format!("{}m {}s", minutes, seconds)
        } else if input < 86400000 {
            let hours = input / 3600000;
            let minutes = (input % 3600000) / 60000;
            format!("{}h {}m", hours, minutes)
        } else {
            let days = input / 86400000;
            let hours = (input % 86400000) / 3600000;
            format!("{}d {}h", days, hours)
        }
    }

    pub fn truncate(s: &str, len: usize) -> String {
        if s.len() <= len {
            s.to_string()
        } else {
            format!("{}…", &s[..len.saturating_sub(1)])
        }
    }

    pub fn truncate_middle(s: &str, max_length: usize) -> String {
        if s.len() <= max_length {
            s.to_string()
        } else {
            let ellipsis = "…";
            let keep_start = ((max_length - ellipsis.len()) as f64 / 2.0).ceil() as usize;
            let keep_end = ((max_length - ellipsis.len()) as f64 / 2.0).floor() as usize;

            format!("{}{}{}",
                &s[..keep_start],
                ellipsis,
                &s[s.len().saturating_sub(keep_end)..]
            )
        }
    }

    pub fn pluralize(count: u64, singular: &str, plural: &str) -> String {
        let template = if count == 1 { singular } else { plural };
        template.replace("{}", &count.to_string())
    }
}

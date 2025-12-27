use regex::Regex;

pub mod Color {
    #[derive(Debug, Clone)]
    pub struct Rgb {
        pub r: u8,
        pub g: u8,
        pub b: u8,
    }

    pub fn is_valid_hex(hex: Option<&str>) -> bool {
        match hex {
            Some(h) => Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap().is_match(h),
            None => false,
        }
    }

    pub fn hex_to_rgb(hex: &str) -> Result<Rgb, Box<dyn std::error::Error + Send + Sync>> {
        if !is_valid_hex(Some(hex)) {
            return Err("Invalid hex color format".into());
        }

        let r = u8::from_str_radix(&hex[1..3], 16)?;
        let g = u8::from_str_radix(&hex[3..5], 16)?;
        let b = u8::from_str_radix(&hex[5..7], 16)?;

        Ok(Rgb { r, g, b })
    }

    pub fn hex_to_ansi_bold(hex: Option<&str>) -> Option<String> {
        if !is_valid_hex(hex) {
            return None;
        }

        let rgb = hex_to_rgb(hex.unwrap()).ok()?;
        Some(format!("\x1b[38;2;{};{};{}m\x1b[1m", rgb.r, rgb.g, rgb.b))
    }
}

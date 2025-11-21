//! Output encoding module
//!
//! Provides output encoding for various formats to prevent injection attacks
//! and ensure safe rendering of user-controlled data.

use serde::{Deserialize, Serialize};

/// Output encoding result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncodingResult {
    /// Original data
    pub original: String,

    /// Encoded data
    pub encoded: String,

    /// Encoding format used
    pub format: EncodingFormat,
}

/// Supported encoding formats
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EncodingFormat {
    /// HTML entity encoding
    Html,

    /// URL encoding
    Url,

    /// JSON encoding
    Json,

    /// XML encoding
    Xml,

    /// Base64 encoding
    Base64,

    /// CSV encoding
    Csv,

    /// JavaScript encoding
    JavaScript,
}

/// Output encoder for various formats
pub struct OutputEncoder;

impl OutputEncoder {
    /// Encode data for HTML context
    pub fn encode_html(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                '&' => "&amp;".to_string(),
                '<' => "&lt;".to_string(),
                '>' => "&gt;".to_string(),
                '"' => "&quot;".to_string(),
                '\'' => "&#x27;".to_string(),
                '/' => "&#x2F;".to_string(),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Encode data for URL context
    pub fn encode_url(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
                _ => format!("%{:02X}", c as u8),
            })
            .collect()
    }

    /// Encode data for JSON context
    pub fn encode_json(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                '"' => "\\\"".to_string(),
                '\\' => "\\\\".to_string(),
                '\n' => "\\n".to_string(),
                '\r' => "\\r".to_string(),
                '\t' => "\\t".to_string(),
                '\x08' => "\\b".to_string(),
                '\x0C' => "\\f".to_string(),
                c if c.is_control() => format!("\\u{:04x}", c as u32),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Encode data for XML context
    pub fn encode_xml(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                '&' => "&amp;".to_string(),
                '<' => "&lt;".to_string(),
                '>' => "&gt;".to_string(),
                '"' => "&quot;".to_string(),
                '\'' => "&apos;".to_string(),
                '/' => "&#x2F;".to_string(),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Encode data for Base64
    pub fn encode_base64(data: &str) -> String {
        use base64::{engine::general_purpose, Engine as _};
        general_purpose::STANDARD.encode(data.as_bytes())
    }

    /// Decode Base64 data
    pub fn decode_base64(data: &str) -> Result<String, String> {
        use base64::{engine::general_purpose, Engine as _};
        general_purpose::STANDARD
            .decode(data)
            .map_err(|e| format!("Base64 decode error: {}", e))
            .and_then(|bytes| {
                String::from_utf8(bytes)
                    .map_err(|e| format!("UTF-8 decode error: {}", e))
            })
    }

    /// Encode data for CSV context
    pub fn encode_csv(data: &str) -> String {
        if data.contains(',') || data.contains('"') || data.contains('\n') {
            format!("\"{}\"", data.replace('"', "\"\""))
        } else {
            data.to_string()
        }
    }

    /// Encode data for JavaScript context
    pub fn encode_javascript(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                '"' => "\\\"".to_string(),
                '\\' => "\\\\".to_string(),
                '\n' => "\\n".to_string(),
                '\r' => "\\r".to_string(),
                '\t' => "\\t".to_string(),
                '<' => "\\x3c".to_string(),
                '>' => "\\x3e".to_string(),
                '&' => "\\x26".to_string(),
                '\'' => "\\x27".to_string(),
                '/' => "\\/".to_string(),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Encode data for attribute context (HTML attributes)
    pub fn encode_attribute(data: &str) -> String {
        data.chars()
            .map(|c| match c {
                '"' => "&quot;".to_string(),
                '&' => "&amp;".to_string(),
                '<' => "&lt;".to_string(),
                '>' => "&gt;".to_string(),
                '\'' => "&#x27;".to_string(),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Encode data for CSS context
    pub fn encode_css(data: &str) -> String {
        data.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_string()
                } else {
                    format!("\\{:x} ", c as u32)
                }
            })
            .collect()
    }

    /// Sanitize and encode for safe display
    pub fn sanitize_and_encode(data: &str, format: EncodingFormat) -> String {
        match format {
            EncodingFormat::Html => Self::encode_html(data),
            EncodingFormat::Url => Self::encode_url(data),
            EncodingFormat::Json => Self::encode_json(data),
            EncodingFormat::Xml => Self::encode_xml(data),
            EncodingFormat::Base64 => Self::encode_base64(data),
            EncodingFormat::Csv => Self::encode_csv(data),
            EncodingFormat::JavaScript => Self::encode_javascript(data),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_html() {
        let input = "<script>alert('xss')</script>";
        let encoded = OutputEncoder::encode_html(input);
        assert_eq!(
            encoded,
            "&lt;script&gt;alert(&#x27;xss&#x27;)&lt;&#x2F;script&gt;"
        );
    }

    #[test]
    fn test_encode_url() {
        let input = "hello world!";
        let encoded = OutputEncoder::encode_url(input);
        assert_eq!(encoded, "hello%20world%21");
    }

    #[test]
    fn test_encode_json() {
        let input = r#"{"key": "value"}"#;
        let encoded = OutputEncoder::encode_json(input);
        assert!(encoded.contains("\\\""));
    }

    #[test]
    fn test_encode_xml() {
        let input = "<tag>content</tag>";
        let encoded = OutputEncoder::encode_xml(input);
        assert_eq!(encoded, "&lt;tag&gt;content&lt;&#x2F;tag&gt;");
    }

    #[test]
    fn test_encode_base64() {
        let input = "hello world";
        let encoded = OutputEncoder::encode_base64(input);
        assert_eq!(encoded, "aGVsbG8gd29ybGQ=");
    }

    #[test]
    fn test_decode_base64() {
        let input = "aGVsbG8gd29ybGQ=";
        let decoded = OutputEncoder::decode_base64(input);
        assert!(decoded.is_ok());
        assert_eq!(decoded.unwrap(), "hello world");
    }

    #[test]
    fn test_encode_csv() {
        let input = "hello, world";
        let encoded = OutputEncoder::encode_csv(input);
        assert_eq!(encoded, "\"hello, world\"");
    }

    #[test]
    fn test_encode_javascript() {
        let input = "alert('xss')";
        let encoded = OutputEncoder::encode_javascript(input);
        assert!(encoded.contains("\\x27"));
    }

    #[test]
    fn test_encode_attribute() {
        let input = r#"value" onclick="alert('xss')"#;
        let encoded = OutputEncoder::encode_attribute(input);
        assert_eq!(
            encoded,
            "value&quot; onclick=&quot;alert(&#x27;xss&#x27;)"
        );
    }

    #[test]
    fn test_encode_css() {
        let input = "color: red;";
        let encoded = OutputEncoder::encode_css(input);
        assert!(!encoded.contains(":"));
    }
}

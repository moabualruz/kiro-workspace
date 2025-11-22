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


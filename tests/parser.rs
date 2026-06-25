#[path = "../src/models.rs"]
mod models;
#[path = "../src/parser.rs"]
mod parser;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_email() {
        assert_eq!(
            parser::extract_email("Contact us at hello@cryptobot.io for info"),
            Some("hello@cryptobot.io".to_string())
        );
        assert_eq!(
            parser::extract_email("No email here, just vibes."),
            None
        );
    }

    #[test]
    fn test_extract_website() {
        assert_eq!(
            parser::extract_website(Some("https://t.co/xyz123"), "Check out cryptobot.io!"),
            Some("https://t.co/xyz123".to_string())
        );
        // Fallback to bio
        assert_eq!(
            parser::extract_website(None, "Building the future at https://solana.com"),
            Some("https://solana.com".to_string())
        );
    }

    #[test]
    fn test_extract_telegram() {
        assert_eq!(
            parser::extract_telegram("Join our TG: t.me/cryptobot_official", None),
            Some("t.me/cryptobot_official".to_string())
        );
        assert_eq!(
            parser::extract_telegram("Join us: telegram.org/cryptobot_official", None),
            Some("telegram.org/cryptobot_official".to_string())
        );
    }

    #[test]
    fn test_extract_discord() {
        assert_eq!(
            parser::extract_discord("Community: discord.gg/abc123xyz", None),
            Some("discord.gg/abc123xyz".to_string())
        );
        assert_eq!(
            parser::extract_discord("Join discord.com/invite/xyz", None),
            Some("discord.com/invite/xyz".to_string())
        );
    }
}

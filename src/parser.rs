use regex::Regex;

pub fn extract_email(text: &str) -> Option<String> {
    let re = Regex::new(r"([a-zA-Z0-9._-]+@[a-zA-Z0-9._-]+\.[a-zA-Z0-9_-]+)").unwrap();
    re.captures(text).map(|caps| caps[1].to_string())
}

pub fn extract_website(url_field: Option<&str>, bio: &str) -> Option<String> {
    if let Some(url) = url_field {
        if !url.is_empty() {
            return Some(url.to_string());
        }
    }
    let re = Regex::new(r"(https?://[^\s]+)").unwrap();
    re.captures(bio).map(|caps| caps[1].to_string())
}

pub fn extract_telegram(bio: &str, _website: Option<&str>) -> Option<String> {
    let re = Regex::new(r"(t\.me/[a-zA-Z0-9_]+|telegram\.org/[a-zA-Z0-9_]+)").unwrap();
    re.captures(bio).map(|caps| caps[1].to_string())
}

pub fn extract_discord(bio: &str, _website: Option<&str>) -> Option<String> {
    let re = Regex::new(r"(discord\.gg/[a-zA-Z0-9_]+|discord\.com/invite/[a-zA-Z0-9_]+)").unwrap();
    re.captures(bio).map(|caps| caps[1].to_string())
}

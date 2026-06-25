#[path = "../src/models.rs"]
mod models;
#[path = "../src/fetcher.rs"]
mod fetcher;
#[path = "../src/filter.rs"]
mod filter;
#[path = "../src/parser.rs"]
mod parser;

#[cfg(test)]
mod tests {
    use super::*;
    use fetcher::TwitterClient;
    use models::ExtractedData;
    use mockito::Server;

    #[tokio::test]
    async fn test_end_to_end_pipeline() {
        let mut server = Server::new_async().await;
        
        // Mock dataset of 2 results: one > 500 followers, one < 500.
        let mock_response = r#"{
            "data": {
                "search": [
                    { "name": "Big Project", "handle": "big", "followers_count": 1000, "bio": "Too big", "url_field": null, "can_dm": true },
                    { "name": "Small Project", "handle": "small", "followers_count": 400, "bio": "Contact: dev@small.io | t.me/small | discord.gg/small", "url_field": "https://small.io", "can_dm": true }
                ]
            }
        }"#;

        let _mock = server.mock("GET", "/search?q=crypto")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response)
            .create_async().await;

        let url = format!("{}/search", server.url());
        let client = TwitterClient::new_with_base_url(&url, "auth", "ct0");
        
        // 1. Fetch
        let profiles = client.search_profiles("crypto").await.unwrap();
        assert_eq!(profiles.len(), 2);
        
        // 2. Filter
        let filtered = filter::filter_profiles(profiles);
        assert_eq!(filtered.len(), 1);
        
        // 3. Extract
        let mut extracted = Vec::new();
        for p in filtered {
            let email = parser::extract_email(&p.bio);
            let website = parser::extract_website(p.url_field.as_deref(), &p.bio);
            let tg = parser::extract_telegram(&p.bio, website.as_deref());
            let discord = parser::extract_discord(&p.bio, website.as_deref());
            let dm_status = if p.can_dm { "Open".to_string() } else { "Closed".to_string() };
            
            extracted.push(ExtractedData {
                name: p.name,
                email,
                dm_status,
                website,
                telegram: tg,
                discord,
            });
        }
        
        assert_eq!(extracted.len(), 1);
        let res = &extracted[0];
        assert_eq!(res.name, "Small Project");
        assert_eq!(res.email.as_deref(), Some("dev@small.io"));
        assert_eq!(res.website.as_deref(), Some("https://small.io"));
        assert_eq!(res.telegram.as_deref(), Some("t.me/small"));
        assert_eq!(res.discord.as_deref(), Some("discord.gg/small"));
        assert_eq!(res.dm_status, "Open");
    }
}

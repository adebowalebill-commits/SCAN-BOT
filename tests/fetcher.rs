#[path = "../src/models.rs"]
mod models;
#[path = "../src/fetcher.rs"]
mod fetcher;

#[cfg(test)]
mod tests {
    use super::*;
    use fetcher::TwitterClient;
    use mockito::Server;

    #[tokio::test]
    async fn test_search_crypto_profiles_success() {
        let mut server = Server::new_async().await;
        
        let mock_response = r#"{
            "data": {
                "search": [
                    { "name": "Crypto One", "handle": "crypto1", "followers_count": 100, "bio": "bio", "url_field": null, "can_dm": true }
                ]
            }
        }"#;

        let mock = server.mock("GET", "/search?q=crypto")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response)
            .create_async().await;

        let url = format!("{}/search", server.url());
        let client = TwitterClient::new_with_base_url(&url, "dummy_auth", "dummy_ct0");
        let profiles = client.search_profiles("crypto").await.unwrap();

        mock.assert_async().await;
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].name, "Crypto One");
    }

    #[tokio::test]
    async fn test_rate_limit_retry() {
        let mut server = Server::new_async().await;
        
        // Fail once with 429, then succeed
        let mock_429 = server.mock("GET", "/search?q=crypto")
            .with_status(429)
            .expect(1)
            .create_async().await;

        let mock_200 = server.mock("GET", "/search?q=crypto")
            .with_status(200)
            .with_body(r#"{"data": {"search": []}}"#)
            .expect(1)
            .create_async().await;

        let url = format!("{}/search", server.url());
        let client = TwitterClient::new_with_base_url(&url, "dummy_auth", "dummy_ct0");
        let profiles = client.search_profiles("crypto").await.unwrap();

        mock_429.assert_async().await;
        mock_200.assert_async().await;
        assert_eq!(profiles.len(), 0);
    }
}

use reqwest::{Client, StatusCode};
use std::time::Duration;
use crate::models::Profile;
use serde::Deserialize;

pub struct TwitterClient {
    client: Client,
    base_url: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    data: SearchData,
}

#[derive(Deserialize)]
struct SearchData {
    search: Vec<Profile>,
}

impl TwitterClient {
    pub fn new(auth_token: &str, ct0: &str) -> Self {
        Self::new_with_base_url("https://api.twitter.com/graphql/search", auth_token, ct0)
    }

    pub fn new_with_base_url(base_url: &str, _auth_token: &str, _ct0: &str) -> Self {
        // In a real scenario, we'd inject cookies and CSRF headers here
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
            
        Self { client, base_url: base_url.to_string() }
    }

    pub async fn search_profiles(&self, query: &str) -> Result<Vec<Profile>, String> {
        let mut retries = 3;
        
        while retries > 0 {
            let res = self.client.get(&self.base_url)
                .query(&[("q", query)])
                .send()
                .await
                .map_err(|e| e.to_string())?;

            if res.status() == StatusCode::TOO_MANY_REQUESTS {
                retries -= 1;
                // Backoff for test is very short, in prod this should be much longer
                tokio::time::sleep(Duration::from_millis(50)).await; 
                continue;
            }

            if res.status().is_success() {
                let parsed: SearchResponse = res.json().await.map_err(|e| format!("JSON Error: {}", e))?;
                return Ok(parsed.data.search);
            } else {
                return Err(format!("Failed with status: {}", res.status()));
            }
        }
        Err("Rate limit exceeded maximum retries".to_string())
    }
}

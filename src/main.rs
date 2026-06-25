mod models;
mod parser;
mod filter;
mod fetcher;

use fetcher::TwitterClient;
use models::ExtractedData;
use std::env;

#[tokio::main]
async fn main() {
    println!("Initializing SCAN BOT...");

    // Load environment variables for cookies
    dotenvy::dotenv().ok();
    
    let auth_token = env::var("AUTH_TOKEN").unwrap_or_else(|_| "dummy_auth".to_string());
    let ct0 = env::var("CT0").unwrap_or_else(|_| "dummy_ct0".to_string());

    let client = TwitterClient::new(&auth_token, &ct0);
    
    println!("Fetching latest crypto profiles...");
    
    // 1. Fetch
    match client.search_profiles("crypto").await {
        Ok(profiles) => {
            println!("Fetched {} profiles. Applying follower count filter...", profiles.len());
            
            // 2. Filter
            let filtered = filter::filter_profiles(profiles);
            println!("{} profiles passed the filter (< 500 followers). Extracting data...", filtered.len());
            
            // 3. Extract & Parse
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
            
            // 4. Output Data
            if let Ok(json_output) = serde_json::to_string_pretty(&extracted) {
                println!("Final Extracted Data:\n{}", json_output);
            }
        },
        Err(e) => {
            eprintln!("Error fetching profiles: {}", e);
        }
    }
}

#[path = "../src/models.rs"]
mod models;
#[path = "../src/filter.rs"]
mod filter;

#[cfg(test)]
mod tests {
    use super::*;
    use models::Profile;

    #[test]
    fn test_filter_followers_count() {
        let profiles = vec![
            Profile {
                name: "Small Project".to_string(),
                handle: "small".to_string(),
                followers_count: 45,
                bio: "".to_string(),
                url_field: None,
                can_dm: true,
            },
            Profile {
                name: "Borderline Project".to_string(),
                handle: "borderline".to_string(),
                followers_count: 499,
                bio: "".to_string(),
                url_field: None,
                can_dm: true,
            },
            Profile {
                name: "Too Big Project".to_string(),
                handle: "big".to_string(),
                followers_count: 500,
                bio: "".to_string(),
                url_field: None,
                can_dm: true,
            },
            Profile {
                name: "Massive Project".to_string(),
                handle: "massive".to_string(),
                followers_count: 10500,
                bio: "".to_string(),
                url_field: None,
                can_dm: true,
            },
        ];

        let filtered = filter::filter_profiles(profiles);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].followers_count, 45);
        assert_eq!(filtered[1].followers_count, 499);
    }
}

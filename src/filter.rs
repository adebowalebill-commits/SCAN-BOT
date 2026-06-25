use crate::models::Profile;

pub fn filter_profiles(profiles: Vec<Profile>) -> Vec<Profile> {
    profiles.into_iter().filter(|p| p.followers_count < 500).collect()
}

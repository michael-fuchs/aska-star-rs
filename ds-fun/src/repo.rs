use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Data definitions

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct PersonData {
    #[serde(default)]
    pub id: String,
    pub firstname: String,
    pub lastname: String,
}

impl PersonData {
    pub fn new(firstname: String, lastname: String) -> Self {
        Self { id: Uuid::new_v4().to_string(), firstname, lastname }
    }
}


// Access

/// Defaults.
pub fn some_persons() -> Vec<PersonData> {
    vec![
        PersonData::new("John".to_string(), "Doe".to_string()),
        PersonData::new("Kurt".to_string(), "Eller".to_string()),
    ]
}

pub fn find_person_mut<'a>(persons: &'a mut Vec<PersonData>, id: &str) -> Option<&'a mut PersonData> {
    persons.iter_mut().find(|p| p.id == id)
}

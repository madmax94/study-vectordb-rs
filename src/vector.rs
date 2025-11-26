use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vector {
    pub id: String,
    pub values: Vec<f32>,
    pub metadata: HashMap<String, String>,
}

impl Vector {
    pub fn new(id: String, values: Vec<f32>, metadata: Option<HashMap<String, String>>) -> Self {
        match metadata {
            Some(metadata) => Vector {
                id,
                values,
                metadata,
            },
            None => Vector {
                id,
                values,
                metadata: HashMap::new(),
            },
        }
    }

    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    pub fn add_metadata(&mut self, key: String, value: String) -> Result<(), String> {
        match self.metadata.insert(key, value) {
            Some(_) => Ok(()),
            None => Err("Cannot insert o metadata.".to_string()),
        }
    }

    pub fn get_metadata(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }

    pub fn dimensions(&self) -> usize {
        self.values.len()
    }
}


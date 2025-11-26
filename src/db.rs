use serde_json;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};

use crate::similarity::Similarity;
use crate::vector::Vector;

pub trait VectorStore {
    fn new(dimension: usize) -> Self;

    fn get(&self, id: &str) -> Option<&Vector>;

    fn insert(&mut self, vector: Vector) -> Result<(), String>;

    fn search<S: Similarity>(
        &self,
        query_vector: &[f32],
        k: usize,
        similarity: &S,
    ) -> Vec<(&Vector, f32)>;

    fn filter_by<F>(&self, predicate: F) -> Vec<&Vector>
    where
        F: Fn(&Vector) -> bool;

    fn search_with_filters<S, F>(
        &self,
        query_vector: &[f32],
        k: usize,
        similarity: &S,
        predicate: F,
    ) -> Vec<(&Vector, f32)>
    where
        S: Similarity,
        F: Fn(&Vector) -> bool;

    fn remove(&mut self, id: &str) -> Result<(), String>;

    fn load(path: &str) -> Result<Self, String>
    where
        Self: Sized;

    fn save(&self, path: &str) -> Result<(), String>;
}

pub struct VectorDB {
    vectors: HashMap<String, Vector>,
    pub dimension: usize,
    pub size: usize,
}

impl VectorStore for VectorDB {
    fn new(dimension: usize) -> Self {
        VectorDB {
            vectors: HashMap::new(),
            dimension,
            size: 0,
        }
    }

    fn get(&self, id: &str) -> Option<&Vector> {
        self.vectors.get(id)
    }

    fn remove(&mut self, id: &str) -> Result<(), String> {
        match self.vectors.remove(id) {
            Some(_) => {
                self.size -= 1;
                Ok(())
            }
            None => Err("No such key was founded".to_string()),
        }
    }

    fn insert(&mut self, vector: Vector) -> Result<(), String> {
        if vector.dimensions() != self.dimension {
            return Err(format!(
                "Expected dimension {}, got {}",
                self.dimension,
                vector.dimensions()
            ));
        }
        self.vectors.insert(vector.id.clone(), vector);
        self.size += 1;
        Ok(())
    }

    fn search<S: Similarity>(
        &self,
        query_vector: &[f32],
        k: usize,
        similarity: &S,
    ) -> Vec<(&Vector, f32)> {
        let mut search_res = Vec::new();

        for vector in self.vectors.values() {
            let score = similarity.calculate(query_vector, &vector.values);
            search_res.push((vector, score));
        }

        search_res.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        search_res.truncate(k);
        search_res
    }

    fn filter_by<F>(&self, predicate: F) -> Vec<&Vector>
    where
        F: Fn(&Vector) -> bool,
    {
        self.vectors.values().filter(|x| predicate(x)).collect()
    }

    fn search_with_filters<S, F>(
        &self,
        query_vector: &[f32],
        k: usize,
        similarity: &S,
        predicate: F,
    ) -> Vec<(&Vector, f32)>
    where
        S: Similarity,
        F: Fn(&Vector) -> bool,
    {
        let mut prefiltered_scored: Vec<(&Vector, f32)> = self
            .filter_by(predicate)
            .into_iter()
            .map(|x| (x, similarity.calculate(query_vector, &x.values)))
            .collect();

        prefiltered_scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        prefiltered_scored.truncate(k);

        prefiltered_scored
    }

    fn load(path: &str) -> Result<Self, String>
    where
        Self: Sized,
    {
        let mut file = File::open(path).map_err(|e| format!("Failed to open: {}", e))?;

        let mut json = String::new();
        file.read_to_string(&mut json)
            .map_err(|e| format!("Failed to read: {}", e))?;

        let vectors: HashMap<String, Vector> =
            serde_json::from_str(&json).map_err(|e| format!("Failed to deserialize: {}", e))?;

        let dimension = vectors.values().next().map(|v| v.dimensions()).unwrap_or(0);
        let size = vectors.values().len();
        Ok(VectorDB {
            vectors,
            dimension,
            size,
        })
    }

    fn save(&self, path: &str) -> Result<(), String> {
        let mut file = File::create(path).unwrap();

        let serialized = serde_json::to_string(&self.vectors)
            .map_err(|e| format!("Serialization error: {}", e))?;

        file.write_all(serialized.as_bytes())
            .map_err(|e| format!("Failed to write: {}", e))
    }
}


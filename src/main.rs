mod db;
mod similarity;
mod vector;

use std::collections::HashMap;

use db::{VectorDB, VectorStore};
use similarity::{CosineSimilarity, DotProduct, EuclideanDistance, Similarity};
use vector::Vector;

use rand::{Rng, seq::SliceRandom};

fn main() {
    let dim = 10;
    let mut vector_db = VectorDB::new(dim);
    let mut rng = rand::thread_rng();

    let vec_type = vec!["red", "blue", "green"];

    for i in 0..100 {
        let values = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();

        let vector = Vector::new(format!("{}", i), values, None).with_metadata(
            "type".to_string(),
            vec_type
                .choose(&mut rng)
                .expect("Cannot sample")
                .to_string(),
        );

        vector_db.insert(vector).unwrap();
    }

    let query_vec = vec![
        0.35, 0.11, 0.94, -0.03, -0.45, 0.67, 0.21, -0.78, 0.56, -0.12,
    ];
    let mut query_metadata = HashMap::new();
    query_metadata.insert("type".to_string(), "blue".to_string());

    let euc = EuclideanDistance;
    let cos = CosineSimilarity;
    let dp = DotProduct;

    let cos_search = vector_db.search(&query_vec, 3, &cos);
    let euc_search = vector_db.search(&query_vec, 3, &euc);
    let dp_search = vector_db.search(&query_vec, 3, &dp);

    let predicate = |v: &Vector| v.get_metadata("type") == query_metadata.get("type");
    let find_by_tag = vector_db.filter_by(predicate);
    let hybryd_search = vector_db.search_with_filters(&query_vec, 5, &cos, predicate);

    println!("Search results:");
    println!("\tCosine search: {:?}", cos_search);
    println!("\tEuclidean search: {:?}", euc_search);
    println!("\tDot Product search: {:?}", dp_search);

    println!("\nFind by tag");
    println!("\tNum of vectors: {:?}", find_by_tag.len());
    println!("\tVectors: {:?}", find_by_tag);

    println!("\nFind by hybrid search:");
    println!("\t{:?}", hybryd_search);
    vector_db.save("db.json").unwrap();

    let vector_df_loaded = VectorDB::load("db.json").unwrap();
    println!("\nLoaded db size: {}", vector_df_loaded.size)
}

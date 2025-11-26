pub trait Similarity {
    fn calculate(&self, a: &[f32], b: &[f32]) -> f32;
}

pub struct CosineSimilarity;
pub struct EuclideanDistance;
pub struct DotProduct;

impl Similarity for CosineSimilarity {
    fn calculate(&self, a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() {
            panic!("Vector should be of the same size");
        }
        let dot_prod: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_1: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_2: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_1 == 0. || norm_2 == 0. {
            return 0.;
        }

        dot_prod / (norm_1 * norm_2)
    }
}

impl Similarity for EuclideanDistance {
    fn calculate(&self, a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() {
            panic!("Vector should be of the same size");
        }
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y) * (x - y))
            .sum::<f32>()
            .sqrt()
    }
}

impl Similarity for DotProduct {
    fn calculate(&self, a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() {
            panic!("Vector should be of the same size");
        }
        let res: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        -res
    }
}

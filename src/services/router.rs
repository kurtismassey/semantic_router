use fastembed::TextEmbedding;
use super::similarity::cosine_similarity;

pub struct Router {
    model: TextEmbedding,
    threshold: f32,
    routes: Vec<(String, Vec<Vec<f32>>)>,
}

impl Router {
    pub fn new(model: TextEmbedding, threshold: f32) -> Self {
        Self {
            model,
            threshold,
            routes: vec![],
        }
    }

    pub fn add_route(&mut self, label: &str, examples: Vec<String>) {
        let embeddings = self
            .model
            .embed(
                examples
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<String>>(),
                None,
            )
            .expect("Failed to embed examples");
        self.routes.push((label.to_string(), embeddings))
    }

    pub fn identify_route(&mut self, query: &str) -> Option<&str> {
        let query_vec = self
            .model
            .embed(vec![query.to_string()], None)
            .expect("Failed to embed query")
            .into_iter()
            .next()?;

        let mut best_score = 0.0;
        let mut best_label = None;

        for (label, embeddings) in &self.routes {
            let max_similarity = embeddings
                .iter()
                .map(|e| cosine_similarity(e, &query_vec))
                .fold(0.0_f32, |a, b| a.max(b));

            if max_similarity >= self.threshold && max_similarity > best_score {
                best_label = Some(label.as_str());
                best_score = max_similarity;
            }
        }

        best_label
    }
}

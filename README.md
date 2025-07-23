# semantic_router

A semantic router for matching queries to routes/labels using text embeddings.

### Example

```rust
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use semantic_router::Router;

fn main() {
    let model = TextEmbedding::try_new(InitOptions::new(EmbeddingModel::AllMiniLML6V2))
        .expect("Failed to load embedding model");
    let mut router = Router::new(model, 0.6);

    router.add_route(
        "Housing", // route label
        vec![
            "My landlord is not responding to my calls".to_string(),
            "My landlord is looking to sell the property".to_string(),
            // ... more examples ...
        ],
    );

    let query = "I'm having issues with my landlord";
    match router.identify_route(query) {
        Some(route) => println!("Matched route: {}", route),
        None => println!("No match found."),
    }
}
```
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use std::io::{self, Write};
use semantic_router::Router;

fn main() {
    println!("### --- Start of Semantic Routing --- ###\n\n");

    let model = TextEmbedding::try_new(InitOptions::new(EmbeddingModel::AllMiniLML6V2))
        .expect("Failed to load embedding model");

    let mut router = Router::new(model, 0.60);

    router.add_route(
        "GVA and Hate Crime",
        vec![
            "I want to report a hate crime".to_string(),
            "How do I get help for gender-based violence?".to_string(),
            "Someone threatened me because of my identity".to_string(),
            "What should I do if I experience a hate incident?".to_string(),
            "I need legal advice about domestic abuse".to_string(),
            "I've been the victim of a racist attack".to_string(),
            "I believe I was targeted because of my religion".to_string(),
            "I was attacked because of my sexual orientation".to_string(),
            "I am experiencing harassment due to my ethnicity".to_string(),
            "I need support after a hate crime incident".to_string(),
            "I've received threats because of my gender".to_string(),
            "How do I report gender-based violence to the police?".to_string(),
            "What legal options are there for hate crime victims?".to_string(),
            "I want to know my rights after a hate crime".to_string(),
        ],
    );

    router.add_route(
        "Housing",
        vec![
            "My landlord is evicting me".to_string(),
            "I have problems with my tenancy agreement".to_string(),
            "How do I get repairs done in my flat?".to_string(),
            "I am facing homelessness, what can I do?".to_string(),
            "My rent has increased unfairly".to_string(),
            "I am being evicted".to_string(),
            "I am being threatened with eviction".to_string(),
            "My landlord refuses to fix the heating".to_string(),
            "I need help with a housing dispute".to_string(),
            "What are my rights as a tenant?".to_string(),
            "I am homeless and need legal advice".to_string(),
            "How do I challenge a rent increase?".to_string(),
            "I have been served a notice to quit".to_string(),
        ],
    );

    router.add_route(
        "Consumer Goods and Services",
        vec![
            "I want to return a faulty product".to_string(),
            "The service I paid for was not delivered".to_string(),
            "How do I complain about a retailer?".to_string(),
            "My online order never arrived".to_string(),
            "I need help with a warranty claim".to_string(),
            "I was sold a defective item".to_string(),
            "I want a refund for poor service".to_string(),
            "The shop refuses to exchange my purchase".to_string(),
            "How do I get compensation for a bad product?".to_string(),
            "I'm having issues with a service provider".to_string(),
            "I need legal advice about a consumer contract".to_string(),
            "What are my rights when a product is not as described?".to_string(),
            "How do I escalate a complaint about a company?".to_string(),
        ],
    );

    loop {
        print!("Enter query: ");
        io::stdout().flush().unwrap();

        let mut query = String::new();
        if io::stdin().read_line(&mut query).is_err() {
            break;
        }

        let query = query.trim();

        if query.eq_ignore_ascii_case("bye") {
            break;
        }

        match router.identify_route(query) {
            Some(route) => println!("Matched route: {}\n", route),
            None => println!("No match found."),
        }
    }

    println!("\n\n### --- End of Semantic Routing --- ###")
}

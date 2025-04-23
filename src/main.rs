use actix_files::Files;
use actix_web::{App, HttpServer};

mod routes;
mod handlers;
mod models;
mod llm; // <-- Added this line for your LLM logic

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Server running at http://localhost:8080");

    HttpServer::new(|| {
        App::new()
            .configure(routes::config)
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

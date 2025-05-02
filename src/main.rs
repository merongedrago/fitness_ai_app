use actix_cors::Cors;
use actix_files::Files;
use actix_web::{
    http::header, middleware::Logger, get, post, web, App, HttpResponse, HttpServer, Responder,
};
use serde::Deserialize;

// in Cargo.toml add:
// actix-web = "4"
// actix-files = "0.6"
// actix-cors = "0.6"
// env_logger = "0.9"
// serde = { version = "1.0", features = ["derive"] }
// the-cloud-collective = "…"

mod ollama_interface;
use the_cloud_collective::WorkoutRequest;

#[derive(Deserialize, Debug)]
struct GeneratePlanRequest {
    name_of_user: String,
    goal: String,
    fitness_level: String,
    workout_days: u32,
    notes: Option<String>,
}


#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}


#[post("/generate-plan")]
async fn generate_plan(data: web::Json<GeneratePlanRequest>) -> impl Responder {
    // 1) Log incoming payload
    println!("📥 /generate-plan called with: {:?}", &data);

    let workout_request = WorkoutRequest {
        name_of_user: data.name_of_user.clone(),
        main_goal: data.goal.clone(),
        fitness_level: data.fitness_level.clone(),
        workout_days: data.workout_days,
        preferred_workout_types: vec!["Cardio".to_string(), "Strength".to_string()],
        reminder_time: None,
        personal_notes: data.notes.clone(),
    };

    // 2) Talk to ollama
    match ollama_interface::talk_to_ollama(workout_request).await {
        Ok(Some(plan)) => {
            println!("✅ plan generated OK");
            HttpResponse::Ok().json(serde_json::json!({
                "data": plan.schedule,
                "encouragement": plan.encouragement
            }))
        }
        Err(e) => {
            eprintln!("❌ Error generating plan: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error generating plan: {:?}", e))
        }
        Ok(None) => {
            eprintln!("⚠️ Ollama returned no plan");
            HttpResponse::InternalServerError().body("No plan returned by Ollama.")
        }
    }
}

// #[actix_web::main]
// async fn main() -> std::io::Result<()> {
//     HttpServer::new(|| {
//         App::new()
//             .service(health)
//     })

// }
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // start logger
    env_logger::init();
    println!("🚀 Server running at http://localhost:50005");

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default()) // logs each request
            .wrap(Cors::permissive()) // during dev allow all origins
            .service(generate_plan)
            .service(health)
            // serve static frontend files
            .service(Files::new("/", "./frontend").index_file("index.html"))
            // pretty URL redirects
            .route(
                "/about",
                web::get().to(|| async {
                    HttpResponse::MovedPermanently()
                        .append_header((header::LOCATION, "/about.html"))
                        .finish()
                }),
            )
            .route(
                "/how-it-works",
                web::get().to(|| async {
                    HttpResponse::MovedPermanently()
                        .append_header((header::LOCATION, "/how-it-works.html"))
                        .finish()
                }),
            )
        // .route("/contact", web::get().to(|| async {
        //     HttpResponse::MovedPermanently()
        //         .append_header((header::LOCATION, "/contact.html"))
        //         .finish()
        // }))
    })
    .bind(("0.0.0.0", 50005))?
    .run()
    .await
}

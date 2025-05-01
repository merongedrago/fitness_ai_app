use actix_files::Files;
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::error::Error;
use the_cloud_collective::{OllamaClient, ScheduleResponse, WorkoutPlan, WorkoutRequest};
mod ollama_interface;

#[derive(Deserialize)]
struct ScheduleRequest {
    pub name_of_user: String,
    pub type_of_schedule: String,
    pub main_goal: String,
    pub fitness_level: String,
    pub workout_days: u32,
    pub preferred_workout_types: String,
    pub reminder_time: Option<String>,
    pub personal_notes: Option<String>,
}

#[post("/testing_api")]
async fn testing_api(data: web::Json<ScheduleRequest>) -> impl Responder {
    // Example workout request
    let workout_request = WorkoutRequest {
        name_of_user: data.name_of_user.clone(),
        main_goal: data.main_goal.clone(),
        fitness_level: data.fitness_level.clone(),
        workout_days: data.workout_days.clone(),
        preferred_workout_types: vec![data.preferred_workout_types.clone()], // vec!["Cardio".to_string(), "Core".to_string()],
        reminder_time: Some("7:00 AM".to_string()),
        personal_notes: Some("I have a knee injury, need low-impact exercises".to_string()),
    };

    // println!("{}",&data.name_of_user);

    match ollama_interface::talk_to_ollama(workout_request).await {
        Ok(Some(plan)) => HttpResponse::Ok().json(ScheduleResponse {
            result: plan.schedule + &"\n\n" + &plan.encouragement,
        }),
        Err(_) => todo!(),
        Ok(None) => todo!(),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running at http://localhost:50005");
    HttpServer::new(|| {
        App::new()
            .service(testing_api)
            .service(Files::new("/", "./frontend").index_file("test.html"))
    })
    .bind(("0.0.0.0", 50005))?
    .run()
    .await
}

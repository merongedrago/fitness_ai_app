use actix_web::{web, HttpResponse, Responder};
use crate::models::WorkoutFormData;
use crate::llm::call_model;
use serde_json::json;

pub async fn generate_plan(form: web::Json<WorkoutFormData>) -> impl Responder {
    let input = form.into_inner();

    // Call simulated or actual LLM
    let plan = call_model(&input).await;

    HttpResponse::Ok().json(json!({
        "message": "Workout plan generated.",
        "data": plan
    }))
}

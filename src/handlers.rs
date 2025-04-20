use actix_web::{web, HttpResponse, Responder};
use crate::models::WorkoutFormData;
use serde_json::json;

pub async fn generate_plan(form: web::Json<WorkoutFormData>) -> impl Responder {
    // For now, just echo the input to test flow
    HttpResponse::Ok().json(json!({
        "message": "Workout plan received!",
        "data": form.into_inner()
    }))
}

pub async fn download_ics() -> impl Responder {
    let ics_data = r#"BEGIN:VCALENDAR
VERSION:2.0
BEGIN:VEVENT
DTSTART:20250501T090000Z
DTEND:20250501T100000Z
SUMMARY:Workout: Upper Body Strength
END:VEVENT
END:VCALENDAR"#;

    HttpResponse::Ok()
        .content_type("text/calendar")
        .append_header(("Content-Disposition", "attachment; filename=\"schedule.ics\""))
        .body(ics_data)
}

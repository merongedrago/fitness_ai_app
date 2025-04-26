use the_cloud_collective::{OllamaClient, WorkoutRequest, ScheduleResponse, WorkoutPlan};
use std::error::Error;


pub async fn talk_to_ollama(workout_request: WorkoutRequest) -> Result<Option<WorkoutPlan>, Box<dyn Error>> {
    let client = OllamaClient::new(None);
    
    if !client.is_api_running().await {
        eprintln!("Error: Ollama API is not running");
        return Ok(None);
    }
    
    match client.generate_workout_plan(&workout_request).await {
        Ok(plan) => Ok(Some(plan)),
        Err(e) => {
            eprintln!("Error generating workout plan: {}", e);
            Ok(None) // Or you could propagate the error with Err(e.into())
        }
    }
}
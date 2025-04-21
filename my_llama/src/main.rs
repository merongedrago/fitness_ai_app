use my_llama::{OllamaClient, WorkoutRequest};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = OllamaClient::new(None);
    
    if !client.is_api_running().await {
        eprintln!("Error: Ollama API is not running");
        return Ok(());
    }
    
    // Example workout request
    let workout_request = WorkoutRequest {
        main_goal: "Losing Weight".to_string(),
        fitness_level: "Beginner".to_string(),
        workout_days: 3,
        preferred_workout_types: vec!["Cardio".to_string(), "Core".to_string()],
        reminder_time: Some("7:00 AM".to_string()),
        personal_notes: Some("I have a knee injury, need low-impact exercises".to_string()),
    };
    
    println!("Generating your personalized workout plan...\n");
    
    match client.generate_workout_plan(&workout_request).await {
        Ok(plan) => {
            println!("=== YOUR WORKOUT PLAN ===\n");
            println!("{}\n", plan.schedule);
            println!("=== MOTIVATION ===\n");
            println!("{}\n", plan.encouragement);
        }
        Err(e) => {
            eprintln!("Error generating workout plan: {}", e);
        }
    }
    
    Ok(())
}
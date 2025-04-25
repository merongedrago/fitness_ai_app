use my_llama::{OllamaClient, WorkoutRequest};
use std::error::Error;
use std::io::{self, Write};

fn get_user_input(prompt: &str) -> String {
    print!("{}: ", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = OllamaClient::new(None);
    
    if !client.is_api_running().await {
        eprintln!("Error: Ollama API is not running");
        return Ok(());
    }
    
    println!("=== Workout Plan Generator ===\n");
    
    // Collect user input
    let main_goal = get_user_input("Main Goal (Losing Weight/Building Strength)");
    let fitness_level = get_user_input("Fitness Level (Beginner/Intermediate/Advanced)");
    let workout_days: u32 = get_user_input("Workout Days Per Week (1-7)")
        .parse()
        .unwrap_or(3);
    
    println!("Preferred Workout Types (comma-separated):");
    println!("Options: Cardio, Strength, Core, Yoga, HIIT");
    let workout_types_str = get_user_input("Your choices");
    let preferred_workout_types: Vec<String> = workout_types_str
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    
    let reminder_time = {
        let input = get_user_input("Reminder Time (e.g., 7:00 AM, or leave blank)");
        if input.is_empty() { None } else { Some(input) }
    };
    
    let personal_notes = {
        let input = get_user_input("Personal Notes (any injuries, preferences, etc., or leave blank)");
        if input.is_empty() { None } else { Some(input) }
    };
    
    let workout_request = WorkoutRequest {
        main_goal,
        fitness_level,
        workout_days,
        preferred_workout_types,
        reminder_time,
        personal_notes,
    };
    
    println!("\nGenerating your personalized workout plan...\n");
    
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
use crate::models::WorkoutFormData;
use serde_json::json;
use reqwest::Client;

pub async fn call_model(data: &WorkoutFormData) -> String {
    let prompt = format!(
        "Create a personalized workout plan based on the following info:\n\
        - Goal: {}\n\
        - Fitness Level: {}\n\
        - Workout Days Per Week: {}\n\
        - Gym Access: {}\n\
        - Equipment: {}\n\
        - Diet Interest: {}\n\
        - Vegan: {}\n\
        - Notes: {}\n",
        data.goal,
        data.fitness_level,
        data.workout_days,
        data.gym_access,
        data.equipment.clone().unwrap_or_else(|| "None".to_string()),
        data.diet_interest,
        data.vegan.map_or("No".to_string(), |v| if v { "Yes" } else { "No" }.to_string()),
        data.notes.clone().unwrap_or_else(|| "None".to_string())
    );

    let body = json!({
        "model": "llama3",
        "prompt": prompt,
        "stream": false
    });

    let client = Client::new();
    let response = client
        .post("http://localhost:11434/api/generate")
        .json(&body)
        .send()
        .await;

    match response {
        Ok(res) => {
            let json: serde_json::Value = res.json().await.unwrap_or_default();
            json["response"]
                .as_str()
                .unwrap_or("⚠️ LLM response was empty.")
                .to_string()
        }
        Err(e) => format!("❌ LLM call failed: {}", e),
    }
}

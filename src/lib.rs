use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Serialize)]
pub struct ScheduleResponse {
    pub result: String,
}

#[derive(Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<GenerateOptions>,
}

#[derive(Serialize)]
pub struct GenerateOptions {
    pub temperature: f32,
    pub top_p: f32,
    pub seed: Option<i32>,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkoutRequest {
    pub name_of_user: String,
    pub main_goal: String,
    pub fitness_level: String,
    pub workout_days: u32,
    pub preferred_workout_types: Vec<String>,
    pub reminder_time: Option<String>,
    pub personal_notes: Option<String>,
    pub training_for_event: Option<bool>,
    pub event_name: Option<String>,
    pub event_date: Option<String>,
    pub target_goal_date: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WorkoutPlan {
    pub schedule: String,
    pub encouragement: String,
}

pub struct OllamaClient {
    base_url: String,
    client: Client,
}

impl OllamaClient {
    pub fn new(base_url: Option<&str>) -> Self {
        Self {
            base_url: base_url.unwrap_or("http://localhost:11434").to_string(),
            client: Client::new(),
        }
    }

    async fn generate(&self, prompt: &str, model: &str) -> Result<String, Box<dyn Error>> {
        let url = format!("{}/api/generate", self.base_url);

        let request = GenerateRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
            options: Some(GenerateOptions {
                temperature: 0.1,
                top_p: 0.9,
                seed: Some(42),
            }),
        };

        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json::<GenerateResponse>()
            .await?;

        Ok(response.response)
    }

    pub async fn is_api_running(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);
        match self.client.get(&url).send().await {
            Ok(response) => response.status().is_success(),
            Err(_) => false,
        }
    }

    pub async fn generate_workout_plan(&self, request: &WorkoutRequest) -> Result<WorkoutPlan, Box<dyn Error>> {
        let prompt = format!(
            r#"Generate a personalized workout plan based on the following information:
Name: {}
Main Goal: {}
Fitness Level: {}
Workout Days Per Week: {}
Preferred Workout Types: {}
Personal Notes: {}
Training for Event: {}
Event Name: {}
Event Date: {}
Target Goal Date: {}

Format your response EXACTLY as follows (use markdown table syntax for the schedule):

WORKOUT SCHEDULE:
[Insert a 7-day weekly TABLE showing the workout plan with days as columns and details as rows. You MUST format the table as HTML TABLE with html TAG.]

ENCOURAGEMENT:
[Insert a motivational message tailored to their goal and fitness level and add their name to personalize it]

Important: Keep the table concise. Use headers: Day | Workout | Duration | Intensity
"#,
            request.name_of_user,
            request.main_goal,
            request.fitness_level,
            request.workout_days,
            request.preferred_workout_types.join(", "),
            request.personal_notes.as_deref().unwrap_or("None provided"),
            request.training_for_event.map(|b| if b { "Yes" } else { "No" }).unwrap_or("Not specified"),
            request.event_name.as_deref().unwrap_or("Not specified"),
            request.event_date.as_deref().unwrap_or("Not specified"),
            request.target_goal_date.as_deref().unwrap_or("Not specified")
        );

        let response = self.generate(&prompt, "llama3.2:latest").await?;

        // Parse the response into schedule and encouragement
        let parts: Vec<&str> = response.split("ENCOURAGEMENT:").collect();

        let schedule = if parts.len() > 0 {
            parts[0].replace("WORKOUT SCHEDULE:", "").trim().to_string()
        } else {
            response.clone()
        };

        let encouragement = if parts.len() > 1 {
            parts[1].trim().to_string()
        } else {
            "You've got this! Stay consistent and you'll see results.".to_string()
        };

        Ok(WorkoutPlan {
            schedule,
            encouragement,
        })
    }
}

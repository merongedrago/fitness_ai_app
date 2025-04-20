use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct WorkoutFormData {
    pub name: Option<String>,
    pub current_weight: f32,
    pub current_height: f32,
    pub goal: String,
    pub target_weight: Option<f32>,
    pub fitness_level: String,
    pub gym_access: bool,
    pub equipment: Option<String>,
    pub diet_interest: bool,
    pub calorie_intake: Option<u32>,
    pub vegan: Option<bool>,
    pub workout_days: u8,
    pub target_date: Option<String>,
    pub notes: Option<String>,
}

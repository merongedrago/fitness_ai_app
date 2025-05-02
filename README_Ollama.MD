# Remove?


# my_llama - AI Workout Plan Generator

A Rust-based client for generating personalized workout plans using Ollama and Llama 3.2.

## Prerequisites

1. **Install Ollama**: Download from [https://ollama.com/](https://ollama.com/)
2. **Pull the Llama 3.2 model**: 
   ```bash
   ollama pull llama3.2:latest
   ```
3. **Verify Ollama is running**: The API should start automatically, but you can check by running:
   ```bash
   curl http://localhost:11434/api/tags
   ```

## Installation

1. **Clone the repository**:
   ```bash
   git clone <your-repo-url>
   cd my_llama
   ```

2. **Install Rust**: If you don't have Rust installed, get it from [https://rustup.rs/](https://rustup.rs/)

3. **Build the project**:
   ```bash
   cargo build
   ```

## Usage

### Option 1: Run with Example Data

```bash
cargo run
```

This will generate a workout plan using predefined example data:
- Main Goal: Losing Weight
- Fitness Level: Beginner
- Workout Days: 3
- Preferred Workout Types: Cardio, Core
- Reminder Time: 7:00 AM
- Personal Notes: "I have a knee injury, need low-impact exercises"

### Option 2: Use the Interactive CLI

```bash
cargo run --example cli_workout_generator
```

The CLI will prompt you for:
- Main Goal (Losing Weight/Building Strength)
- Fitness Level (Beginner/Intermediate/Advanced)
- Workout Days Per Week (1-7)
- Preferred Workout Types (Cardio, Strength, Core, Yoga, HIIT)
- Reminder Time (optional)
- Personal Notes (optional)


## Output Format

The generated workout plan includes:
1. A weekly schedule in markdown table format
2. A personalized motivational message

Example output:
```
=== YOUR WORKOUT PLAN ===

| Day       | Workout      | Duration | Intensity |
|-----------|-------------|----------|-----------|
| Monday    | Cardio Walk | 30 min   | Low       |
| Tuesday   | Core        | 20 min   | Moderate  |
| Wednesday | Rest        | -        | -         |
...

=== MOTIVATION ===

Remember, consistency is key! Start slow and listen to your body...
```

## Troubleshooting

1. **"Error: Ollama API is not running"**: Make sure Ollama is installed and running. The API typically starts automatically on installation.

2. **Timeout errors**: The first request might take longer as the model loads into memory. Subsequent requests should be faster.

3. **Compilation errors**: Ensure you have the latest Rust toolchain installed (`rustup update`).
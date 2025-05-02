# FormulateFit — by The Cloud Collective

FormulateFit creates structured, AI-personalized workout plans to help users train with confidence,clarity, and consistency, regardless matter their lifestyle. Our app leverages local LLM inference via Ollama to generate dynamic fitness plans tailored to each user’s unique goals, preferences, and availability.

**Built by The Cloud Collective:**
- Eric Ortega Rodriguez  
- Peter de Guzman  
- Meron Gedrago  
- Leonard Eshun  
- Zachary Fennie  

---

## Demo Video  
> [adding link here once we finish]

---

## Motivation
The goal of this project is to deploy an open-source LLM locally using a Rust-based web service, enabling the generation of structured workout plans tailored to user goals, preferences, and availability. Users can specify details such as their fitness focus (e.g., strength, cardio, flexibility), available days, and daily time commitment. Based on this input, the system produces a weekly workout schedule with personalized recommendations including exercise names, reps, durations, and rest periods.

Throughout the project lifecycle, we aimed to containerize the service using Docker, deploy it via AWS ECS and Fargate. We implemented a GitLab CI/CD pipeline for continuous integration and delivery. We also configured system monitoring using AWS CloudWatch to track performance and resource usage. For a walkthrough of the system's functionality and architecture, please refer to the demo video mentioned above.

## AWS ECR 
![ECR Screenshot](ecr_repo.png)

## Website Preview 
![Website Preview 1](website_1.png)

![Website Preview 2](website_2.png)

## Features

- **Personalized Workout Plans**: Generate customized fitness schedules based on:
  - User's name for personalized motivation
  - Fitness goals
  - Experience level
  - Available workout days per week
  - Preferred exercise types
  - Personal health notes
- **Multiple Interfaces**:
  - Web-based UI with dark/light theme toggle
  - Command Line Interface (CLI)
- **HTML Table Formatting**: Presents workout schedules in a clean, structured format
- **Personalized Motivation**: Includes encouraging messages tailored to the user's goals

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [Ollama](https://ollama.ai/) running locally
- Llama3.2 model installed in Ollama (`ollama pull llama3.2:latest`)

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/formulatefit
   cd formulatefit
   ```

2. Ensure Ollama is installed and running with the required model:
   ```bash
   ollama pull llama3.2:latest
   ```

3. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

### Web Interface

1. Start the server:
   ```bash
   cargo run --release
   ```

2. Access the web interface at `http://localhost:50005`

3. Use the form to create your personalized workout plan:
   - Enter your name
   - Select your main goal (Lose Weight or Build Strength)
   - Choose your fitness level (Beginner, Intermediate, Advanced)
   - Specify how many days per week you want to work out
   - Select your preferred workout types
   - Add any personal notes (injuries, preferences, etc.)
   - Click "Generate My Plan"

### CLI Interface

Run the CLI application:

```bash
cargo run --example cli_workout_generator
```

Follow the interactive prompts to enter your fitness preferences:
- Main Goal (e.g., "Losing Weight", "Building Strength")
- Fitness Level (Beginner/Intermediate/Advanced)
- Workout Days Per Week (1-7)
- Preferred Workout Types (Cardio, Strength, Core, Yoga, HIIT)
- Reminder Time (optional)
- Personal Notes (optional)

## API Endpoints

#### `POST /generate-plan`

Generates a workout plan based on provided parameters.

**Request Body:**
```json
{
  "name_of_user": "John",
  "goal": "Lose weight",
  "fitness_level": "Beginner",
  "workout_days": 3,
  "notes": "Recovering from knee injury"
}
```

**Response:**
```json
{
  "data": "HTML-formatted workout schedule table",
  "encouragement": "Personalized motivational message for John"
}
```

## Frontend Features

- **Responsive Design**: Works on mobile and desktop browsers
- **Dark/Light Theme Toggle**: Switch between dark and light modes
- **Interactive Form**: Easy-to-use interface for creating workout plans
- **Dynamic Results**: Displays workout plan in a well-formatted HTML table
- **Personalized Messages**: Includes custom encouragement with user's name

## Project Structure

- `src/main.rs` - Web server implementation using Actix
- `src/ollama_interface.rs` - Interface for communicating with Ollama API
- `src/lib.rs` - Core types and functionality exposed as the-cloud-collective crate
- `misc/examples/cli_workout_generator.rs` - Command-line interface implementation
- `frontend/` - Static HTML/CSS files for the web interface
  - `index.html` - Main landing page with workout plan form
  - `about.html` - About page with project information
  - `how-it-works.html` - Explanation page for user guidance
  - `styles.css` - Table styling for workout plans
  - `test.html` - Test page for API functionality

## Configuration

The Ollama client defaults to connecting to `http://localhost:11434`. You can customize this by modifying the `OllamaClient::new()` call in the code.

## Dependencies

### Main Dependencies
- actix-web - Web server framework
- actix-files - Static file serving
- actix-cors - CORS middleware
- reqwest - HTTP client
- serde - Serialization/deserialization
- tokio - Async runtime

See `Cargo.toml` for complete dependency list.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request


## Conclusion 

The FormulateFit project demonstrates how large language models can be harnessed to deliver personalized, dynamic fitness guidance through a clean and efficient Rust-based web service. By usingh Ollama for local inference, Actix Web for fast request handling, and AWS ECS for scalable deployment, the system achieves both performance and accessibility. Continuous integration with GitLab and real-time monitoring via CloudWatch ensure the service remains robust and maintainable over time.

This project showcases how open-source LLMs can be integrated into health and wellness applications, empowering users to take control of their fitness journeys with AI-generated workout plans tailored to their unique needs. Whether for casual users or fitness enthusiasts, FormulateFit provides a seamless experience that adapts to lifestyles—not the other way around.
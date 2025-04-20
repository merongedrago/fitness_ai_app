# SmartGoal.ai Architecture

## Overview
This backend service is built in Rust using Actix-Web. It receives workout planning input, structures it for LLM prompt generation, and responds with personalized plans.

## Project Structure
- `main.rs`: Launches the Actix web server.
- `routes.rs`: Defines all routes.
- `handlers.rs`: Implements route logic.
- `models.rs`: Contains input form data struct.
- `static/index.html`: Frontend placeholder.
- `download.ics`: Route to get workout schedule as a calendar file.

## API Endpoints
- `POST /generate-plan` — Accepts form input (JSON)
- `GET /download.ics` — Returns `.ics` file

## To Run
```bash
cargo run

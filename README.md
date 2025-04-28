# FormulateFit - Personalized Workout Planner

## Project Overview
FormulateFit is an AI-powered workout planner designed to generate personalized fitness plans for users. The application takes input from users regarding their personal fitness goals, limitations, available equipment, and workout preferences, and uses an open-source ML model to create a tailored workout schedule.

## Team Members
- **Eric Ortega Rodriguez**
- **Leonard Eshun**
- **Meron Gedrago**
- **Peter de Guzman**
- **Zachary Fennie**

---

## Project Requirements

### 1. **Obtain Open Source ML Model**
   - Select and acquire an open-source machine learning model capable of providing fitness-related inferences.
   
### 2. **Create Rust Web Service for Model Inferences**
   - Develop a web service in Rust that serves the machine learning model to generate workout plans based on user input.

### 3. **Containerize Service and Deploy to Kubernetes**
   - Containerize the Rust web service using Docker and deploy it on Kubernetes for scalability and reliability.

### 4. **Implement CI/CD Pipeline**
   - Set up a Continuous Integration and Continuous Deployment pipeline to automate testing, building, and deployment.

### 5. **Monitoring and Metrics**
   - Implement system monitoring and metrics collection to track the health and performance of the service.

### 6. **Documentation and Demo Video**
   - Thorough documentation of the project setup, deployment, and usage instructions.
   - Create a demonstration video showcasing the system functionality, performance, and use case.

---

## How It Works

FormulateFit allows users to enter their fitness profile, including details such as fitness level, specific goals, and available equipment. Once the form is submitted, the data is sent to an AI model that generates a personalized workout plan. The model response is then formatted and displayed for the user.

---

## Tech Stack

- **Rust**: Used for the web service and machine learning model inference.
- **Docker**: Used for containerization.
- **Kubernetes**: For orchestrating the deployment and ensuring scalability.
- **CI/CD**: Automated pipeline for continuous development.
- **AWS CloudFormation**: For deploying cloud resources.

---

## Installation

1. **Clone the repository**:
    ```bash
    git clone https://gitlab.com/dukeaiml/ids721-spring2025/TheCloudCollective
    ```

2. **Install dependencies**:
    - Make sure you have Rust installed:
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

    - Install the required dependencies:
    ```bash
    cargo build
    ```

3. **Run the application**:
    - Start the application with:
    ```bash
    cargo run
    ```

---

## How to Use

1. **Access the application** by visiting `http://localhost:50005`.
2. **Fill out the form** with your fitness goals and preferences.
3. **Submit the form** to generate your personalized workout plan.

---

## Contributing

We welcome contributions! If you’d like to contribute to this project, follow the steps below:

1. Fork this repository.
2. Create a new branch (`git checkout -b feature-name`).
3. Commit your changes (`git commit -am 'Add new feature'`).
4. Push to the branch (`git push origin feature-name`).
5. Create a new Pull Request.

---

**Powered by CloudFormation**: Eric Ortega Rodriguez, Leonard Eshun, Meron Gedrago, Peter de Guzman, and Zachary Fennie – Duke MIDS Class of 2026.

---

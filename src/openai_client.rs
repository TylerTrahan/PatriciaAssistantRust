use reqwest::Client;

pub struct OpenAiClient {
    http: Client,
    api_key: String,
    model: String,
}

impl OpenAiClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            http: Client::new(),
            api_key,
            model,
        }
    }

    pub async fn plan_mission(&self, _mission: &str) -> anyhow::Result<String> {
        // TODO: call OpenAI chat/completions with a planner prompt; return JSON array of steps.
        Ok("[]".into())
    }

    pub async fn run_step(&self, _prompt: &str) -> anyhow::Result<String> {
        // TODO: call OpenAI chat/completions with a step prompt; return JSON {status, result, next_action?}.
        Ok("{}".into())
    }
}

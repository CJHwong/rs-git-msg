use anyhow::{Result, anyhow};
use async_trait::async_trait;
use reqwest::{Client, header::HeaderValue, redirect::Policy};
use serde::Serialize;
use serde_json::Value;

use super::AiProvider;

#[derive(Debug)]
pub struct GeminiProvider {
    client: Client,
    base_url: String,
    model: String,
    api_key: HeaderValue,
    verbose: bool,
}

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct Part {
    text: String,
}

impl GeminiProvider {
    pub fn new(base_url: &str, model: &str, api_key: &str, verbose: bool) -> Result<Self> {
        let mut api_key = HeaderValue::from_str(api_key)?;
        api_key.set_sensitive(true);
        Ok(Self {
            // The custom API key header must stay on the configured endpoint.
            client: Client::builder().redirect(Policy::none()).build()?,
            base_url: base_url.to_string(),
            model: model.to_string(),
            api_key,
            verbose,
        })
    }
}

fn extract_content(json: &Value) -> Result<String> {
    if let Some(candidates) = json.get("candidates").and_then(Value::as_array)
        && let Some(candidate) = candidates.first()
        && let Some(content) = candidate.get("content")
        && let Some(parts) = content.get("parts").and_then(Value::as_array)
        && let Some(part) = parts.first()
        && let Some(text) = part.get("text").and_then(Value::as_str)
    {
        return Ok(text.to_string());
    }

    if json.get("error").is_some() {
        return Err(anyhow!("Gemini API returned an error"));
    }
    Err(anyhow!("Failed to parse Gemini response"))
}

#[async_trait]
impl AiProvider for GeminiProvider {
    async fn generate_text(&self, prompt: &str) -> Result<String> {
        if self.verbose {
            println!("Sending request to Gemini API...");
        }

        let request = GeminiRequest {
            contents: vec![Content {
                parts: vec![Part {
                    text: prompt.to_string(),
                }],
            }],
        };

        let url = format!(
            "{}/v1beta/models/{}:generateContent",
            self.base_url, self.model
        );

        let response = self
            .client
            .post(&url)
            .header("x-goog-api-key", self.api_key.clone())
            .json(&request)
            .send()
            .await
            .map_err(|error| anyhow!("Connection to Gemini failed: {}", error.without_url()))?;

        let status = response.status();
        if self.verbose {
            println!("Gemini API response status: {status}");
        }
        if !status.is_success() {
            return Err(anyhow!("Gemini API returned HTTP {status}"));
        }

        let json = response.json().await.map_err(reqwest::Error::without_url)?;
        extract_content(&json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn test_generate_text_sends_key_in_header() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let provider = GeminiProvider::new(&base_url, "test", "fixture-value", false).unwrap();
        let server = async {
            let (socket, _) = listener.accept().await.unwrap();
            let (reader, mut writer) = socket.into_split();
            let mut headers = BufReader::new(reader).lines();
            assert_eq!(
                headers.next_line().await.unwrap().unwrap(),
                "POST /v1beta/models/test:generateContent HTTP/1.1"
            );
            let mut found_key = false;
            while let Some(header) = headers.next_line().await.unwrap() {
                if header.is_empty() {
                    break;
                }
                found_key |= header == "x-goog-api-key: fixture-value";
            }
            assert!(found_key);
            let body = r#"{"candidates":[{"content":{"parts":[{"text":"fixture result"}]}}]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            writer.write_all(response.as_bytes()).await.unwrap();
        };

        let (_, result) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(server, provider.generate_text("fixture prompt"))
        })
        .await
        .unwrap();
        assert_eq!(result.unwrap(), "fixture result");
    }

    #[tokio::test]
    async fn test_generate_text_success() {
        let json_str = r#"{
            "candidates": [{
                "content": {
                    "parts": [{ "text": "feat: Implement new feature" }]
                }
            }]
        }"#;

        let result = extract_content(&serde_json::from_str(json_str).unwrap());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "feat: Implement new feature");
    }

    #[tokio::test]
    async fn test_generate_text_error() {
        let json_str = r#"{"error": "API key missing"}"#;

        let result = extract_content(&serde_json::from_str(json_str).unwrap());
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Gemini API returned an error"
        );
    }
}

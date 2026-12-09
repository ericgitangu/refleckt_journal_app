use aws_lambda_events::event::cloudwatch_events::CloudWatchEvent;
use journal_common::lambda_runtime::{run, service_fn, Error, LambdaEvent};
use aws_sdk_dynamodb::error::DisplayErrorContext;
use aws_sdk_dynamodb::operation::transact_write_items::TransactWriteItemsError;
use aws_sdk_dynamodb::types::{AttributeValue, Put, TransactWriteItem, Update};
use journal_common::{
    chrono, get_dynamo_client, publish_event, serde_json, JournalError,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::env;

// Event data structure
#[derive(Debug, Deserialize)]
struct EntryEvent {
    entry_id: String,
    tenant_id: String,
    user_id: String,
    title: String,
    content: String,
}

// AI Provider enum to represent different LLM providers
enum AiProvider {
    OpenAI,
    Anthropic,
    // Legacy model using rust-bert
    RustBert,
}

// Analysis result structure
#[derive(Debug, Serialize)]
struct EntryAnalysis {
    entry_id: String,
    tenant_id: String,
    user_id: String,
    sentiment: String,
    sentiment_score: f32,
    keywords: Vec<String>,
    suggested_categories: Vec<String>,
    insights: Option<String>,
    reflections: Option<String>,
    provider: String,
}

// OpenAI API structures
#[derive(Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
}

#[derive(Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
}

// Get AI provider based on configuration
fn get_ai_provider() -> AiProvider {
    let provider = env::var("AI_PROVIDER").unwrap_or_else(|_| "openai".to_string());
    
    match provider.to_lowercase().as_str() {
        "openai" => AiProvider::OpenAI,
        "anthropic" => AiProvider::Anthropic,
        "rustbert" => AiProvider::RustBert,
        _ => AiProvider::OpenAI, // Default to OpenAI
    }
}

// API key getters
fn get_openai_api_key() -> Result<String, JournalError> {
    env::var("OPENAI_API_KEY").map_err(|_| {
        JournalError::ConfigurationError("OPENAI_API_KEY environment variable is not set".into())
    })
}

fn get_anthropic_api_key() -> Result<String, JournalError> {
    env::var("ANTHROPIC_API_KEY").map_err(|_| {
        JournalError::ConfigurationError("ANTHROPIC_API_KEY environment variable is not set".into())
    })
}

// Process entry with OpenAI
async fn analyze_with_openai(entry: &EntryEvent) -> Result<EntryAnalysis, JournalError> {
    let api_key = get_openai_api_key()?;
    let client = reqwest::Client::new();
    
    // Prepare prompt for analysis
    let system_prompt = "You are an AI journal assistant that analyzes journal entries. \
                         Analyze the entry and provide: \
                         1. The sentiment (positive, negative, or neutral) \
                         2. A sentiment score between -1.0 (very negative) and 1.0 (very positive) \
                         3. 5 keywords from the entry \
                         4. 3 suggested categories for the entry \
                         5. A brief insight about the entry \
                         6. A reflective question to help the writer think deeper \
                         Format your response as JSON with fields: sentiment, sentiment_score, keywords, suggested_categories, insights, reflections";
    
    let entry_text = format!("Title: {}\n\nContent: {}", entry.title, entry.content);
    
    let request = OpenAIRequest {
        model: env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o".to_string()),
        messages: vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: entry_text,
            },
        ],
        temperature: 0.3,
        max_tokens: 1000,
    };
    
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| JournalError::ExternalApiError(format!("OpenAI API request failed: {}", e)))?;
        
    let response_body: OpenAIResponse = response
        .json()
        .await
        .map_err(|e| JournalError::ExternalApiError(format!("Failed to parse OpenAI response: {}", e)))?;
        
    if response_body.choices.is_empty() {
        return Err(JournalError::ExternalApiError("Empty response from OpenAI".into()));
    }
    
    let analysis_json = response_body.choices[0].message.content.clone();
    
    // Parse JSON response from LLM
    let analysis_value: Value = serde_json::from_str(&analysis_json)
        .map_err(|e| JournalError::ExternalApiError(format!("Failed to parse analysis JSON: {}", e)))?;
    
    let sentiment = analysis_value["sentiment"].as_str()
        .unwrap_or("neutral")
        .to_string();
    
    let sentiment_score = analysis_value["sentiment_score"].as_f64()
        .unwrap_or(0.0) as f32;
    
    let keywords = analysis_value["keywords"].as_array()
        .map(|arr| arr.iter().filter_map(|k| k.as_str().map(String::from)).collect())
        .unwrap_or_else(Vec::new);
    
    let suggested_categories = analysis_value["suggested_categories"].as_array()
        .map(|arr| arr.iter().filter_map(|c| c.as_str().map(String::from)).collect())
        .unwrap_or_else(Vec::new);
    
    let insights = analysis_value["insights"].as_str()
        .map(String::from);
    
    let reflections = analysis_value["reflections"].as_str()
        .map(String::from);
    
    Ok(EntryAnalysis {
        entry_id: entry.entry_id.clone(),
        tenant_id: entry.tenant_id.clone(),
        user_id: entry.user_id.clone(),
        sentiment,
        sentiment_score,
        keywords,
        suggested_categories,
        insights,
        reflections,
        provider: "openai".to_string(),
    })
}

// Process entry with Anthropic
const DEFAULT_ANTHROPIC_MODEL: &str = "claude-haiku-5-5";

const ANTHROPIC_SYSTEM_PROMPT: &str = "You are an AI journal assistant that analyzes journal entries. \
    Give the sentiment, a sentiment score between -1.0 (very negative) and 1.0 (very positive), \
    5 keywords from the entry, 3 suggested categories, a brief insight about the entry, \
    and a reflective question to help the writer think deeper.";

/// Body for `POST /v1/messages`. Structured output guarantees the reply is JSON
/// in this shape; thinking is off because this is a short extraction.
fn anthropic_request(model: &str, entry: &EntryEvent) -> Value {
    serde_json::json!({
        "model": model,
        "max_tokens": 1000,
        "thinking": {"type": "disabled"},
        "output_config": {
            "effort": "low",
            "format": {
                "type": "json_schema",
                "schema": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["sentiment", "sentiment_score", "keywords",
                                 "suggested_categories", "insights", "reflections"],
                    "properties": {
                        "sentiment": {"type": "string", "enum": ["positive", "negative", "neutral"]},
                        "sentiment_score": {"type": "number"},
                        "keywords": {"type": "array", "items": {"type": "string"}},
                        "suggested_categories": {"type": "array", "items": {"type": "string"}},
                        "insights": {"type": "string"},
                        "reflections": {"type": "string"}
                    }
                }
            }
        },
        "system": ANTHROPIC_SYSTEM_PROMPT,
        "messages": [{
            "role": "user",
            "content": format!("Title: {}\n\nContent: {}", entry.title, entry.content)
        }]
    })
}

/// The analysis object from a Messages API reply, or why there isn't one.
fn anthropic_analysis(response: &Value) -> Result<Value, JournalError> {
    let fail = |why: String| JournalError::ExternalApiError(why);

    if let Some(message) = response["error"]["message"].as_str() {
        return Err(fail(format!("Anthropic API error: {}", message)));
    }
    if let Some(reason @ ("refusal" | "max_tokens")) = response["stop_reason"].as_str() {
        return Err(fail(format!("Anthropic gave no complete analysis: {}", reason)));
    }
    let text = response["content"]
        .as_array()
        .and_then(|blocks| blocks.iter().find(|b| b["type"] == "text"))
        .and_then(|block| block["text"].as_str())
        .ok_or_else(|| fail("Empty response from Anthropic".into()))?;

    serde_json::from_str(text).map_err(|e| fail(format!("Failed to parse analysis JSON: {}", e)))
}

/// Strings from a JSON array, without blanks or repeats (DynamoDB string sets
/// reject both).
fn string_set(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in value.as_array().into_iter().flatten().filter_map(Value::as_str) {
        if !item.trim().is_empty() && !out.iter().any(|seen| seen == item) {
            out.push(item.to_string());
        }
    }
    out
}

async fn analyze_with_anthropic(entry: &EntryEvent) -> Result<EntryAnalysis, JournalError> {
    let api_key = get_anthropic_api_key()?;
    let model = env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| DEFAULT_ANTHROPIC_MODEL.to_string());

    let response: Value = reqwest::Client::new()
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&anthropic_request(&model, entry))
        .send()
        .await
        .map_err(|e| JournalError::ExternalApiError(format!("Anthropic API request failed: {}", e)))?
        .json()
        .await
        .map_err(|e| JournalError::ExternalApiError(format!("Failed to parse Anthropic response: {}", e)))?;

    let analysis = anthropic_analysis(&response)?;

    Ok(EntryAnalysis {
        entry_id: entry.entry_id.clone(),
        tenant_id: entry.tenant_id.clone(),
        user_id: entry.user_id.clone(),
        sentiment: analysis["sentiment"].as_str().unwrap_or("neutral").to_string(),
        sentiment_score: analysis["sentiment_score"].as_f64().unwrap_or(0.0).clamp(-1.0, 1.0) as f32,
        keywords: string_set(&analysis["keywords"]),
        suggested_categories: string_set(&analysis["suggested_categories"]),
        insights: analysis["insights"].as_str().map(String::from),
        reflections: analysis["reflections"].as_str().map(String::from),
        provider: "anthropic".to_string(),
    })
}

// Process entry with fallback analysis (basic text analysis without ML models)
// Note: rust-bert is not available on Lambda ARM64, so we fallback to API-based analysis
async fn analyze_with_rustbert(entry: &EntryEvent) -> Result<EntryAnalysis, JournalError> {
    // Fallback to OpenAI when rust-bert is not available
    tracing::warn!("rust-bert not available on Lambda ARM64, falling back to OpenAI");
    analyze_with_openai(entry).await
}

async fn analyze_entry(
    event: &EntryEvent,
) -> Result<EntryAnalysis, JournalError> {
    // Select provider based on configuration
    match get_ai_provider() {
        AiProvider::OpenAI => analyze_with_openai(event).await,
        AiProvider::Anthropic => analyze_with_anthropic(event).await,
        AiProvider::RustBert => analyze_with_rustbert(event).await,
    }
}

/// Save the analysis only if its entry still exists. Returns `false` when the
/// entry (or the whole account) was deleted while the model was running.
async fn save_analysis(
    dynamo_client: &aws_sdk_dynamodb::Client,
    entries_table: &str,
    insights_table: &str,
    analysis: &EntryAnalysis,
) -> Result<bool, JournalError> {
    let mut item = HashMap::new();
    item.insert("entry_id".to_string(), AttributeValue::S(analysis.entry_id.clone()));
    item.insert("tenant_id".to_string(), AttributeValue::S(analysis.tenant_id.clone()));
    item.insert("user_id".to_string(), AttributeValue::S(analysis.user_id.clone()));
    item.insert("sentiment".to_string(), AttributeValue::S(analysis.sentiment.clone()));
    item.insert("sentiment_score".to_string(), AttributeValue::N(analysis.sentiment_score.to_string()));
    item.insert("provider".to_string(), AttributeValue::S(analysis.provider.clone()));
    
    if !analysis.keywords.is_empty() {
        item.insert("keywords".to_string(), AttributeValue::Ss(analysis.keywords.clone()));
    }
    
    if !analysis.suggested_categories.is_empty() {
        item.insert(
            "suggested_categories".to_string(),
            AttributeValue::Ss(analysis.suggested_categories.clone()),
        );
    }
    
    // Add insights and reflections if present
    if let Some(insights) = &analysis.insights {
        item.insert("insights".to_string(), AttributeValue::S(insights.clone()));
    }
    
    if let Some(reflections) = &analysis.reflections {
        item.insert("reflections".to_string(), AttributeValue::S(reflections.clone()));
    }
    
    // Add created_at timestamp
    let timestamp = chrono::Utc::now().to_rfc3339();
    item.insert("created_at".to_string(), AttributeValue::S(timestamp));
    
    // One transaction: score the entry and store the insights, or neither.
    // Without the condition, UpdateItem would recreate a deleted entry.
    let update = Update::builder()
        .table_name(entries_table)
        .key("id", AttributeValue::S(analysis.entry_id.clone()))
        .key("tenant_id", AttributeValue::S(analysis.tenant_id.clone()))
        .update_expression("SET sentiment_score = :score")
        .condition_expression("user_id = :user")
        .expression_attribute_values(":score", AttributeValue::N(analysis.sentiment_score.to_string()))
        .expression_attribute_values(":user", AttributeValue::S(analysis.user_id.clone()))
        .build()
        .map_err(|e| JournalError::DatabaseError(format!("Failed to build entry update: {}", e)))?;
    let put = Put::builder()
        .table_name(insights_table)
        .set_item(Some(item))
        .build()
        .map_err(|e| JournalError::DatabaseError(format!("Failed to build insights write: {}", e)))?;

    let result = dynamo_client
        .transact_write_items()
        .transact_items(TransactWriteItem::builder().update(update).build())
        .transact_items(TransactWriteItem::builder().put(put).build())
        .send()
        .await;

    match result {
        Ok(_) => Ok(true),
        Err(e) if entry_is_gone(e.as_service_error()) => Ok(false),
        Err(e) => Err(JournalError::DatabaseError(format!(
            "Failed to save insights: {}",
            DisplayErrorContext(&e)
        ))),
    }
}

/// True when the transaction was cancelled by the entry's ownership condition.
fn entry_is_gone(error: Option<&TransactWriteItemsError>) -> bool {
    match error {
        Some(TransactWriteItemsError::TransactionCanceledException(cancelled)) => cancelled
            .cancellation_reasons()
            .first()
            .is_some_and(|reason| reason.code() == Some("ConditionalCheckFailed")),
        _ => false,
    }
}

async fn handler(
    event: LambdaEvent<CloudWatchEvent<Value>>,
) -> Result<(), Error> {
    // Parse event
    let detail = event.payload.detail.ok_or_else(|| {
        Box::new(JournalError::ValidationError("Missing event detail".to_string())) as Box<dyn std::error::Error + Send + Sync>
    })?;

    let entry_event = match serde_json::from_value::<EntryEvent>(detail) {
        Ok(entry) => entry,
        Err(e) => {
            tracing::error!("Failed to parse event: {}", e);
            return Err(Box::new(JournalError::ValidationError(format!("Invalid event data: {}", e))));
        }
    };
    
    tracing::info!(
        "Processing entry: {} for user {} in tenant {}",
        entry_event.entry_id,
        entry_event.user_id,
        entry_event.tenant_id
    );
    
    // Analyze entry using configured provider
    let analysis = match analyze_entry(&entry_event).await {
        Ok(analysis) => analysis,
        Err(e) => {
            tracing::error!("Analysis failed: {}", e);
            return Err(Box::new(e));
        }
    };
    
    // Save analysis results
    let dynamo_client = get_dynamo_client().await;
    let entries_table = std::env::var("ENTRIES_TABLE").unwrap_or_else(|_| "reflekt-entries".to_string());
    let insights_table = std::env::var("INSIGHTS_TABLE").unwrap_or_else(|_| "reflekt-insights".to_string());
    match save_analysis(&dynamo_client, &entries_table, &insights_table, &analysis).await {
        Ok(true) => {}
        Ok(false) => {
            tracing::info!("Entry {} was deleted; discarding its analysis", analysis.entry_id);
            return Ok(());
        }
        Err(e) => {
            tracing::error!("Failed to save analysis: {}", e);
            return Err(Box::new(e));
        }
    }
    
    // Publish event for insights ready
    let mut event_detail = serde_json::json!({
        "entry_id": analysis.entry_id,
        "tenant_id": analysis.tenant_id,
        "user_id": analysis.user_id,
        "sentiment": analysis.sentiment,
        "sentiment_score": analysis.sentiment_score,
        "keywords": analysis.keywords,
        "suggested_categories": analysis.suggested_categories,
        "provider": analysis.provider,
    });
    
    // Add insights and reflections if present
    if let Some(insights) = &analysis.insights {
        event_detail["insights"] = serde_json::Value::String(insights.clone());
    }
    
    if let Some(reflections) = &analysis.reflections {
        event_detail["reflections"] = serde_json::Value::String(reflections.clone());
    }
    
    if let Err(e) = publish_event("AiInsightsReady", event_detail).await {
        tracing::error!("Failed to publish event: {}", e);
        // Continue anyway - this is non-critical
    }
    
    tracing::info!("Analysis completed successfully using provider: {}", analysis.provider);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    // Set up tracing - only called once during Lambda cold start
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .without_time()
        .init();

    run(service_fn(handler)).await
}

/// `DYNAMODB_LOCAL_URL=http://127.0.0.1:8765 cargo test -- --ignored`
#[cfg(test)]
mod tests {
    use super::*;
    use aws_sdk_dynamodb::config::{BehaviorVersion, Builder, Credentials, Region};
    use aws_sdk_dynamodb::types::{
        AttributeDefinition, BillingMode, KeySchemaElement, KeyType, ScalarAttributeType,
    };
    use aws_sdk_dynamodb::Client;

    fn local_client() -> Client {
        let url = std::env::var("DYNAMODB_LOCAL_URL").expect("DYNAMODB_LOCAL_URL");
        assert!(
            url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:"),
            "refusing to run against a non-local endpoint"
        );
        Client::from_conf(
            Builder::new()
                .behavior_version(BehaviorVersion::latest())
                .region(Region::new("us-east-1"))
                .endpoint_url(url)
                .credentials_provider(Credentials::new("local", "local", None, None, "test"))
                .build(),
        )
    }

    async fn create_table(client: &Client, table: &str, hash: &str) {
        let mut request = client
            .create_table()
            .table_name(table)
            .billing_mode(BillingMode::PayPerRequest);
        for (name, kind) in [(hash, KeyType::Hash), ("tenant_id", KeyType::Range)] {
            request = request
                .key_schema(
                    KeySchemaElement::builder()
                        .attribute_name(name)
                        .key_type(kind)
                        .build()
                        .unwrap(),
                )
                .attribute_definitions(
                    AttributeDefinition::builder()
                        .attribute_name(name)
                        .attribute_type(ScalarAttributeType::S)
                        .build()
                        .unwrap(),
                );
        }
        request.send().await.unwrap();
    }

    async fn count(client: &Client, table: &str) -> i32 {
        client
            .scan()
            .table_name(table)
            .consistent_read(true)
            .send()
            .await
            .unwrap()
            .count()
    }

    #[tokio::test]
    #[ignore = "needs DynamoDB Local"]
    async fn analysis_of_a_deleted_entry_is_discarded() {
        let client = local_client();
        let run = journal_common::uuid::Uuid::new_v4();
        let (entries, insights) = (format!("entries-{run}"), format!("insights-{run}"));
        create_table(&client, &entries, "id").await;
        create_table(&client, &insights, "entry_id").await;
        let analysis = EntryAnalysis {
            entry_id: "e1".into(),
            tenant_id: "default".into(),
            user_id: "alice".into(),
            sentiment: "neutral".into(),
            sentiment_score: 0.5,
            keywords: vec![],
            suggested_categories: vec![],
            insights: None,
            reflections: None,
            provider: "test".into(),
        };

        // The entry no longer exists: nothing may be written or recreated.
        let saved = save_analysis(&client, &entries, &insights, &analysis).await;
        assert!(!saved.unwrap());
        assert_eq!(count(&client, &entries).await, 0);
        assert_eq!(count(&client, &insights).await, 0);

        client
            .put_item()
            .table_name(&entries)
            .item("id", AttributeValue::S("e1".into()))
            .item("tenant_id", AttributeValue::S("default".into()))
            .item("user_id", AttributeValue::S("alice".into()))
            .send()
            .await
            .unwrap();
        let saved = save_analysis(&client, &entries, &insights, &analysis).await;
        assert!(saved.unwrap());
        assert_eq!(count(&client, &insights).await, 1);

        for table in [&entries, &insights] {
            client.delete_table().table_name(table).send().await.unwrap();
        }
    }
}

#[cfg(test)]
mod anthropic_tests {
    use super::*;
    use serde_json::json;

    fn entry() -> EntryEvent {
        EntryEvent {
            entry_id: "e".into(),
            tenant_id: "t".into(),
            user_id: "u".into(),
            title: "A day".into(),
            content: "Walked.".into(),
        }
    }

    #[test]
    fn request_uses_only_parameters_the_model_accepts() {
        let body = anthropic_request(DEFAULT_ANTHROPIC_MODEL, &entry());
        assert_eq!(body["model"], "claude-haiku-5-5");
        assert!(body.get("temperature").is_none());
        assert_eq!(body["thinking"]["type"], "disabled");
        assert_eq!(body["output_config"]["format"]["type"], "json_schema");
    }

    #[test]
    fn reads_the_text_block_even_when_it_is_not_first() {
        let response = json!({
            "stop_reason": "end_turn",
            "content": [
                {"type": "thinking", "thinking": ""},
                {"type": "text", "text": "{\"sentiment\":\"positive\"}"}
            ]
        });
        assert_eq!(anthropic_analysis(&response).unwrap()["sentiment"], "positive");
    }

    #[test]
    fn surfaces_api_errors_and_incomplete_answers() {
        let error = json!({"type": "error", "error": {"message": "model was retired"}});
        assert!(anthropic_analysis(&error).unwrap_err().to_string().contains("model was retired"));
        for reason in ["refusal", "max_tokens"] {
            let response = json!({"stop_reason": reason, "content": []});
            assert!(anthropic_analysis(&response).unwrap_err().to_string().contains(reason));
        }
    }

    #[test]
    fn string_sets_have_no_duplicates_or_blanks() {
        // DynamoDB rejects a string set that repeats a value or holds "".
        let value = json!(["walk", "calm", "walk", "", "  "]);
        assert_eq!(string_set(&value), vec!["walk".to_string(), "calm".to_string()]);
    }
}

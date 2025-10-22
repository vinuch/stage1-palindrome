use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Deserialize)]
pub struct AnalyzePayload {
    pub value: String,
}

#[derive(Serialize)]
pub struct ResponsePayload {
    pub id: String,
    pub value: String,
    pub properties: Properties,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct Properties {
    pub length: usize,
    pub is_palindrome: bool,
    pub unique_characters: usize,
    pub word_count: usize,
    pub sha256_hash: String,
    pub character_frequency_map: HashMap<char, usize>,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct StringRecord {
    pub id: i32,
    pub value: String,
    pub length: i32,
    pub is_palindrome: bool,
    pub unique_characters: i32,
    pub word_count: i32,
    pub sha256_hash: String,
    pub character_frequency_map: serde_json::Value,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Deserialize)]
pub struct StringFilters {
    pub is_palindrome: Option<bool>,
    pub min_length: Option<i32>,
    pub max_length: Option<i32>,
    pub word_count: Option<i32>,
    pub contains_character: Option<String>,
}

#[derive(Serialize)]
pub struct GetAllResponse {
    pub data: Vec<ResponsePayload>,
    pub count: usize,
    pub filters_applied: serde_json::Value,
}

#[derive(Deserialize)]
pub struct NaturalLanguageQuery {
    pub query: String,
}

#[derive(Serialize)]
pub struct InterpretedQuery {
    pub original: String,
    pub parsed_filters: serde_json::Value,
}

#[derive(Serialize)]
pub struct NaturalLanguageResponse {
    pub data: Vec<ResponsePayload>,
    pub count: usize,
    pub interpreted_query: InterpretedQuery,
}

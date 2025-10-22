use axum::{
    extract::Json,
    extract::Path,
    extract::Query,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Router,
};
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::collections::HashMap;
use std::env;

mod handlers;
mod models;

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Deserialize)]
struct AnalyzePayload {
    value: String,
}

#[derive(Serialize)]
struct ResponsePayload {
    id: String,
    value: String,
    properties: Properties,
    created_at: String,
}

#[derive(Serialize)]
struct Properties {
    length: usize,
    is_palindrome: bool,
    unique_characters: usize,
    word_count: usize,
    sha256_hash: String,
    character_frequency_map: HashMap<char, usize>,
}

#[derive(Deserialize)]
struct StringFilters {
    is_palindrome: Option<bool>,
    min_length: Option<i32>,
    max_length: Option<i32>,
    word_count: Option<i32>,
    contains_character: Option<String>,
}

#[derive(Serialize)]
struct GetAllResponse {
    data: Vec<ResponsePayload>,
    count: usize,
    filters_applied: serde_json::Value,
}

#[derive(sqlx::FromRow, Serialize)]
struct StringRecord {
    id: i32,
    value: String,
    length: i32,            // Remove Option
    is_palindrome: bool,    // Remove Option
    unique_characters: i32, // Remove Option
    word_count: i32,        // Remove Option
    sha256_hash: String,
    character_frequency_map: serde_json::Value,
    created_at: chrono::NaiveDateTime,
}

fn missing_value() -> Result<Json<StringRecord>, (StatusCode, Json<ErrorResponse>)> {
    Err((
        StatusCode::BAD_REQUEST,
        Json(ErrorResponse {
            error: "Invalid request body or missing 'value' field".into(),
        }),
    ))
}

#[axum::debug_handler]
async fn create_string(
    State(pool): State<PgPool>,
    Json(payload): Json<AnalyzePayload>,
) -> Result<Json<StringRecord>, (StatusCode, Json<ErrorResponse>)> {
    if payload.value.trim().is_empty() {
        return missing_value();
    }

    // Compute SHA256 hash
    let mut hasher = Sha256::new();
    hasher.update(&payload.value);
    let hash_result = format!("{:x}", hasher.finalize());

    // Compute character frequency
    let mut char_freq = HashMap::new();
    for c in payload.value.chars() {
        *char_freq.entry(c).or_insert(0) += 1;
    }

    let char_freq_json = serde_json::json!(char_freq);
    let created_at = chrono::Utc::now().naive_utc();

    // let properties = Properties {
    //     length: payload.value.len(),
    //     is_palindrome: payload.value.chars().eq(payload.value.chars().rev()),
    //     unique_characters: char_freq.len(),
    //     word_count: payload.value.split_whitespace().count(),
    //     sha256_hash: hash_result.clone(),
    //     character_frequency_map: char_freq,
    // };

    // let response = ResponsePayload {
    //     id: hash_result,
    //     value: payload.value,
    //     properties,
    //     created_at: chrono::Utc::now().to_rfc3339(),
    // };

    let rec = sqlx::query_as!(
        StringRecord,
        r#"
        INSERT INTO strings (value, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, value, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map, created_at
        "#,
        payload.value,
        payload.value.len() as i32,
        payload.value.chars().eq(payload.value.chars().rev()),
        char_freq.len() as i32,
        payload.value.split_whitespace().count() as i32,
        hash_result,
        char_freq_json,
        created_at
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("Database error: {}", e),
            }),
        )
    })?;
    Ok(Json(rec))
}

#[axum::debug_handler]
async fn get_string(
    Path(string_value): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Json<ResponsePayload>, (StatusCode, Json<ErrorResponse>)> {
    // Fetch the row from the database
    let rec = sqlx::query_as!(
        StringRecord,
        r#"
        SELECT id, value, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map, created_at
        FROM strings
        WHERE value = $1
        "#,
        string_value
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse { error: format!("Database error: {}", e) }),
        )
    })?;

    // If the string wasn't found, return 404
    let rec = match rec {
        Some(r) => r,
        None => {
            return Err((
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "String not found".into(),
                }),
            ))
        }
    };

    // Convert DB row to ResponsePayload
    let response = ResponsePayload {
        id: rec.id.to_string(),
        value: rec.value,
        properties: Properties {
            length: rec.length as usize,                       // No unwrap_or needed
            is_palindrome: rec.is_palindrome,                  // No unwrap_or needed
            unique_characters: rec.unique_characters as usize, // No unwrap_or needed
            word_count: rec.word_count as usize,               // No unwrap_or needed
            sha256_hash: rec.sha256_hash,
            character_frequency_map: serde_json::from_value(rec.character_frequency_map)
                .unwrap_or_default(),
        },
        created_at: rec.created_at.to_string(),
    };

    Ok(Json(response))
}

#[axum::debug_handler]
async fn get_all_strings(
    Query(filters): Query<StringFilters>,
    State(pool): State<PgPool>,
) -> Result<Json<GetAllResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Build dynamic query
    let mut query = String::from(
        "SELECT id, value, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map, created_at FROM strings WHERE 1=1"
    );

    let mut conditions = Vec::new();

    if let Some(is_pal) = filters.is_palindrome {
        conditions.push(format!("is_palindrome = {}", is_pal));
    }

    if let Some(min_len) = filters.min_length {
        conditions.push(format!("length >= {}", min_len));
    }

    if let Some(max_len) = filters.max_length {
        conditions.push(format!("length <= {}", max_len));
    }

    if let Some(wc) = filters.word_count {
        conditions.push(format!("word_count = {}", wc));
    }

    if let Some(ref ch) = filters.contains_character {
        if let Some(c) = ch.chars().next() {
            conditions.push(format!(
                "value LIKE '%{}%'",
                c.to_string().replace("'", "''")
            ));
        }
    }

    for condition in &conditions {
        query.push_str(" AND ");
        query.push_str(condition);
    }

    // Execute query
    let records = sqlx::query_as::<_, StringRecord>(&query)
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Database error: {}", e),
                }),
            )
        })?;

    // Convert to response format
    let data: Vec<ResponsePayload> = records
        .into_iter()
        .map(|rec| ResponsePayload {
            id: rec.id.to_string(),
            value: rec.value,
            properties: Properties {
                length: rec.length as usize,
                is_palindrome: rec.is_palindrome,
                unique_characters: rec.unique_characters as usize,
                word_count: rec.word_count as usize,
                sha256_hash: rec.sha256_hash.clone(),
                character_frequency_map: serde_json::from_value(
                    rec.character_frequency_map.clone(),
                )
                .unwrap_or_default(),
            },
            created_at: rec.created_at.to_string(),
        })
        .collect();

    let count = data.len();

    // Build filters_applied object
    let filters_applied = json!({
        "is_palindrome": filters.is_palindrome,
        "min_length": filters.min_length,
        "max_length": filters.max_length,
        "word_count": filters.word_count,
        "contains_character": filters.contains_character,
    });

    Ok(Json(GetAllResponse {
        data,
        count,
        filters_applied,
    }))
}

pub async fn delete_string(
    Path(string_value): Path<String>,
    State(pool): State<PgPool>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    // Try to delete the string from the database
    let result = sqlx::query!(
        r#"
        DELETE FROM strings
        WHERE value = $1
        "#,
        string_value
    )
    .execute(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("Database error: {}", e),
            }),
        )
    })?;

    // Check if any rows were affected
    if result.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "String not found".into(),
            }),
        ));
    }

    // Return 204 No Content on successful deletion
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() {
    // Load environment variables from .env file
    dotenv().ok();

    // Get the database URL from the environment variables
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // Create a connection pool for PostgreSQL
    let pool = PgPool::connect(&database_url).await.unwrap();

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/strings/{string_value}", get(get_string))
        .route("/strings", get(get_all_strings))
        .route(
            "/strings/filter-by-natural-language",
            get(handlers::natural_language::filter_by_natural_language),
        )
        .route("/strings", post(create_string))
        .route("/strings/{string_value}", delete(delete_string))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

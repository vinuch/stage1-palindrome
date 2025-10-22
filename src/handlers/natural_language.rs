use axum::{
    extract::{Json, Query, State},
    http::StatusCode,
};
use serde_json::json;
use sqlx::{PgPool, QueryBuilder};

use crate::models::*;

pub async fn filter_by_natural_language(
    Query(query_params): Query<NaturalLanguageQuery>,
    State(pool): State<PgPool>,
) -> Result<Json<NaturalLanguageResponse>, (StatusCode, Json<ErrorResponse>)> {
    let filters = match parse_natural_language_query(&query_params.query) {
        Ok(f) => f,
        Err(e) => {
            let status = if e.contains("conflicting") {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::BAD_REQUEST
            };
            return Err((status, Json(ErrorResponse { error: e })));
        }
    };

    let mut query_builder = QueryBuilder::new(
        "SELECT id, value, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map, created_at FROM strings WHERE 1=1"
    );

    let mut parsed_filters_map = serde_json::Map::new();

    if let Some(is_pal) = filters.is_palindrome {
        query_builder.push(" AND is_palindrome = ");
        query_builder.push_bind(is_pal);
        parsed_filters_map.insert("is_palindrome".to_string(), json!(is_pal));
    }

    if let Some(min_len) = filters.min_length {
        query_builder.push(" AND length >= ");
        query_builder.push_bind(min_len);
        parsed_filters_map.insert("min_length".to_string(), json!(min_len));
    }

    if let Some(max_len) = filters.max_length {
        query_builder.push(" AND length <= ");
        query_builder.push_bind(max_len);
        parsed_filters_map.insert("max_length".to_string(), json!(max_len));
    }

    if let Some(wc) = filters.word_count {
        query_builder.push(" AND word_count = ");
        query_builder.push_bind(wc);
        parsed_filters_map.insert("word_count".to_string(), json!(wc));
    }

    if let Some(ref ch) = filters.contains_character {
        if let Some(c) = ch.chars().next() {
            query_builder.push(" AND value LIKE ");
            query_builder.push_bind(format!("%{}%", c));
            parsed_filters_map.insert("contains_character".to_string(), json!(ch));
        }
    }

    let records = query_builder
        .build_query_as::<StringRecord>()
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

    Ok(Json(NaturalLanguageResponse {
        data,
        count,
        interpreted_query: InterpretedQuery {
            original: query_params.query,
            parsed_filters: json!(parsed_filters_map),
        },
    }))
}

fn parse_natural_language_query(query: &str) -> Result<StringFilters, String> {
    let query_lower = query.to_lowercase();
    let mut filters = StringFilters {
        is_palindrome: None,
        min_length: None,
        max_length: None,
        word_count: None,
        contains_character: None,
    };

    if query_lower.contains("palindrome") || query_lower.contains("palindromic") {
        filters.is_palindrome = Some(true);
    }

    if query_lower.contains("single word") || query_lower.contains("one word") {
        filters.word_count = Some(1);
    } else if query_lower.contains("two word") || query_lower.contains("2 word") {
        filters.word_count = Some(2);
    } else if query_lower.contains("three word") || query_lower.contains("3 word") {
        filters.word_count = Some(3);
    }

    if let Some(pos) = query_lower.find("longer than") {
        let after = &query_lower[pos + 11..].trim();
        if let Some(num) = extract_first_number(after) {
            filters.min_length = Some(num + 1);
        }
    } else if let Some(pos) = query_lower.find("more than") {
        let after = &query_lower[pos + 9..].trim();
        if let Some(num) = extract_first_number(after) {
            if query_lower[pos..].contains("character") {
                filters.min_length = Some(num + 1);
            }
        }
    }

    if let Some(pos) = query_lower.find("shorter than") {
        let after = &query_lower[pos + 12..].trim();
        if let Some(num) = extract_first_number(after) {
            filters.max_length = Some(num - 1);
        }
    } else if let Some(pos) = query_lower.find("less than") {
        let after = &query_lower[pos + 9..].trim();
        if let Some(num) = extract_first_number(after) {
            if query_lower[pos..].contains("character") {
                filters.max_length = Some(num - 1);
            }
        }
    }

    if let Some(pos) = query_lower.find("at least") {
        let after = &query_lower[pos + 8..].trim();
        if let Some(num) = extract_first_number(after) {
            if query_lower[pos..].contains("character") {
                filters.min_length = Some(num);
            }
        }
    }

    if let Some(pos) = query_lower.find("exactly") {
        let after = &query_lower[pos + 7..].trim();
        if let Some(num) = extract_first_number(after) {
            if query_lower[pos..].contains("character") {
                filters.min_length = Some(num);
                filters.max_length = Some(num);
            }
        }
    }

    if let Some(letter) = extract_letter_after_pattern(&query_lower, "letter") {
        filters.contains_character = Some(letter.to_string());
    } else if let Some(letter) = extract_letter_after_pattern(&query_lower, "character") {
        filters.contains_character = Some(letter.to_string());
    }

    if query_lower.contains("first vowel") {
        filters.contains_character = Some("a".to_string());
    } else if query_lower.contains("last vowel") {
        filters.contains_character = Some("u".to_string());
    }

    if filters.is_palindrome.is_none()
        && filters.min_length.is_none()
        && filters.max_length.is_none()
        && filters.word_count.is_none()
        && filters.contains_character.is_none()
    {
        return Err("Unable to parse natural language query".to_string());
    }

    if let (Some(min), Some(max)) = (filters.min_length, filters.max_length) {
        if min > max {
            return Err(
                "Query parsed but resulted in conflicting filters: min_length > max_length"
                    .to_string(),
            );
        }
    }

    Ok(filters)
}

fn extract_first_number(s: &str) -> Option<i32> {
    s.split_whitespace()
        .find_map(|word| word.parse::<i32>().ok())
}

fn extract_letter_after_pattern(s: &str, pattern: &str) -> Option<char> {
    if let Some(pos) = s.find(pattern) {
        let after = &s[pos + pattern.len()..].trim();
        for word in after.split_whitespace() {
            let clean_word = word.trim_matches(|c: char| !c.is_alphabetic());
            if clean_word.len() == 1 {
                return clean_word.chars().next();
            }
        }
    }
    None
}

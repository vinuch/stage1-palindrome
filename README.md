# String Analysis API

A RESTful API built with Rust and Axum for analyzing and managing strings with advanced filtering capabilities, including palindrome detection, character frequency analysis, and natural language query processing.

## Features

- ✅ Create and store strings with automatic property analysis
- ✅ SHA256 hash generation for each string
- ✅ Palindrome detection
- ✅ Character frequency mapping
- ✅ Advanced filtering (by length, word count, palindrome status, character containment)
- ✅ Natural language query processing
- ✅ PostgreSQL database storage
- ✅ RESTful API endpoints

## Tech Stack

- **Rust** - Programming language
- **Axum** - Web framework
- **SQLx** - Database toolkit
- **PostgreSQL** - Database
- **Tokio** - Async runtime
- **Serde** - Serialization/deserialization

## Prerequisites

Before you begin, ensure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install) (1.70 or later)
- [PostgreSQL](https://www.postgresql.org/download/) (12 or later)
- [Git](https://git-scm.com/downloads)

## Setup Instructions

### 1. Clone the Repository

```bash
git clone https://github.com/vinuch/stage1-palindrome
cd stage1-palindrome
```

### 2. Database Setup

**Create a PostgreSQL database:**

```bash
# Connect to PostgreSQL
psql -U postgres

# Create database
CREATE DATABASE string_analysis;

# Exit psql
\q
```

**Create the strings table:**

```sql
CREATE TABLE strings (
    id SERIAL PRIMARY KEY,
    value TEXT NOT NULL,
    length INTEGER NOT NULL,
    is_palindrome BOOLEAN NOT NULL,
    unique_characters INTEGER NOT NULL,
    word_count INTEGER NOT NULL,
    sha256_hash TEXT NOT NULL,
    character_frequency_map JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL
);

```

### 3. Environment Configuration

Create a `.env` file in the project root:

```env
DATABASE_URL=postgresql://postgres:your_password@localhost:5432/string_analysis
```

Replace `your_password` with your PostgreSQL password.

### 4. Install Dependencies and Build

```bash
# Build the project
cargo build

# Run the project
cargo run
```

The server will start on `http://localhost:3000`

### 5. Verify Installation

```bash
# Test the health endpoint
curl http://localhost:3000/

# Expected response: "Hello, World!"
```

## API Endpoints

### 1. Create String

Analyze and store a new string.

**Endpoint:** `POST /strings`

**Request Body:**
```json
{
  "value": "racecar"
}
```

**Response (200 OK):**
```json
{
  "id": 1,
  "value": "racecar",
  "length": 7,
  "is_palindrome": true,
  "unique_characters": 4,
  "word_count": 1,
  "sha256_hash": "...",
  "character_frequency_map": {"r": 2, "a": 2, "c": 2, "e": 1},
  "created_at": "2025-10-22T10:00:00"
}
```

**Example:**
```bash
curl -X POST http://localhost:3000/strings \
  -H "Content-Type: application/json" \
  -d '{"value": "racecar"}'
```

### 2. Get Specific String

Retrieve a specific string by its value.

**Endpoint:** `GET /strings/{string_value}`

**Response (200 OK):**
```json
{
  "id": "1",
  "value": "racecar",
  "properties": {
    "length": 7,
    "is_palindrome": true,
    "unique_characters": 4,
    "word_count": 1,
    "sha256_hash": "...",
    "character_frequency_map": {"r": 2, "a": 2, "c": 2, "e": 1}
  },
  "created_at": "2025-10-22T10:00:00"
}
```

**Example:**
```bash
curl http://localhost:3000/strings/racecar
```

### 3. Get All Strings (with Filtering)

Retrieve all strings with optional query parameters.

**Endpoint:** `GET /strings`

**Query Parameters:**
- `is_palindrome` (boolean): Filter by palindrome status
- `min_length` (integer): Minimum string length
- `max_length` (integer): Maximum string length
- `word_count` (integer): Exact word count
- `contains_character` (string): Single character to search for

**Response (200 OK):**
```json
{
  "data": [
    {
      "id": "1",
      "value": "racecar",
      "properties": { /* ... */ },
      "created_at": "2025-10-22T10:00:00"
    }
  ],
  "count": 1,
  "filters_applied": {
    "is_palindrome": true,
    "min_length": null,
    "max_length": null,
    "word_count": null,
    "contains_character": null
  }
}
```

**Examples:**
```bash
# Get all palindromes
curl "http://localhost:3000/strings?is_palindrome=true"

# Get strings with 5-10 characters
curl "http://localhost:3000/strings?min_length=5&max_length=10"

# Get single-word strings
curl "http://localhost:3000/strings?word_count=1"

# Get strings containing 'a'
curl "http://localhost:3000/strings?contains_character=a"

# Combine filters
curl "http://localhost:3000/strings?is_palindrome=true&word_count=1&min_length=5"
```

### 4. Natural Language Filtering

Query strings using natural language.

**Endpoint:** `GET /strings/filter-by-natural-language`

**Query Parameters:**
- `query` (string): Natural language query

**Response (200 OK):**
```json
{
  "data": [ /* array of matching strings */ ],
  "count": 3,
  "interpreted_query": {
    "original": "all single word palindromic strings",
    "parsed_filters": {
      "word_count": 1,
      "is_palindrome": true
    }
  }
}
```

**Supported Query Patterns:**
- "all single word palindromic strings" → `word_count=1, is_palindrome=true`
- "strings longer than 10 characters" → `min_length=11`
- "palindromic strings that contain the first vowel" → `is_palindrome=true, contains_character=a`
- "strings containing the letter z" → `contains_character=z`
- "two word strings" → `word_count=2`
- "strings shorter than 5 characters" → `max_length=4`

**Examples:**
```bash
curl "http://localhost:3000/strings/filter-by-natural-language?query=all%20single%20word%20palindromic%20strings"

curl "http://localhost:3000/strings/filter-by-natural-language?query=strings%20longer%20than%2010%20characters"

curl "http://localhost:3000/strings/filter-by-natural-language?query=strings%20containing%20the%20letter%20z"
```

### 5. Delete String

Delete a string by its value.

**Endpoint:** `DELETE /strings/{string_value}`

**Response (204 No Content):** Empty response body

**Error Response (404 Not Found):**
```json
{
  "error": "String not found"
}
```

**Example:**
```bash
curl -X DELETE http://localhost:3000/strings/racecar
```

## Testing with Sample Data

### Palindromes
```bash
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "racecar"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "level"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "radar"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "civic"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "kayak"}'
```

### Non-Palindromes
```bash
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "hello world"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "rust programming"}'
curl -X POST http://localhost:3000/strings -H "Content-Type: application/json" -d '{"value": "testing"}'
```

### Query Examples
```bash
# Get all palindromes
curl "http://localhost:3000/strings?is_palindrome=true"

# Get single-word palindromes
curl "http://localhost:3000/strings?is_palindrome=true&word_count=1"

# Natural language query
curl "http://localhost:3000/strings/filter-by-natural-language?query=all%20single%20word%20palindromic%20strings"
```

## Project Structure

```
src/
├── main.rs                      # Application entry point
├── models.rs                    # Data structures and types
└── handlers/
    ├── mod.rs                   # Handler module exports
    ├── strings.rs               # String CRUD operations
    └── natural_language.rs      # Natural language processing
```


## Error Handling

The API returns appropriate HTTP status codes:

- `200 OK` - Successful request
- `204 No Content` - Successful deletion
- `400 Bad Request` - Invalid request or missing fields
- `404 Not Found` - Resource not found
- `422 Unprocessable Entity` - Conflicting query filters
- `500 Internal Server Error` - Database or server error

## Development

### Run in Development Mode
```bash
cargo run
```

### Run with Auto-Reload (using cargo-watch)
```bash
cargo install cargo-watch
cargo watch -x run
```

### Run Tests
```bash
cargo test
```

### Check Code
```bash
cargo check
cargo clippy
```

### Format Code
```bash
cargo fmt
```

## Environment Variables

| Variable | Description | Required | Default |
|----------|-------------|----------|---------|
| `DATABASE_URL` | PostgreSQL connection string | Yes | - |

## Troubleshooting

### Database Connection Issues

**Error:** `could not connect to server`

**Solution:** Ensure PostgreSQL is running:
```bash
# Windows
net start postgresql-x64-14

# macOS
brew services start postgresql

# Linux
sudo systemctl start postgresql
```

### Port Already in Use

**Error:** `Address already in use`

**Solution:** Change the port in `main.rs` or kill the process using port 3000:
```bash
# Find process
lsof -i :3000  # macOS/Linux
netstat -ano | findstr :3000  # Windows

# Kill process
kill -9 <PID>  # macOS/Linux
taskkill /PID <PID> /F  # Windows
```

### Compilation Errors

**Solution:** Ensure you're using the latest Rust version:
```bash
rustup update
```

## License

MIT

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Support

For issues and questions, please open an issue on GitHub.
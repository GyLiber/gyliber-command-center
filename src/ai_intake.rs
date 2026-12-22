use crate::{auth, config::AppState};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use time::{Date, OffsetDateTime, format_description::well_known::Rfc3339};
use tower_sessions::Session;

const CSRF: &str = "ai_intake_csrf";
const MAX_BODY: usize = 256 * 1024;
const MAX_RECORDS: usize = 100;
const MAX_OWNER_RECORDS: i64 = 500;

#[derive(Default)]
pub(crate) struct Service {
    pool: Option<PgPool>,
}
impl Service {
    pub(crate) async fn initialize(&mut self, pool: Option<PgPool>) -> anyhow::Result<()> {
        if let Some(pool) = &pool {
            sqlx::raw_sql(include_str!("../migrations/0004_ai_intake.sql"))
                .execute(pool)
                .await?;
        }
        self.pool = pool;
        Ok(())
    }
    pub(crate) fn available(&self) -> bool {
        self.pool.is_some()
    }
    fn pool(&self) -> Option<&PgPool> {
        self.pool.as_ref()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema_version: u8,
    batch_id: String,
    created_at: String,
    records: Vec<Record>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    kind: String,
    title: String,
    summary: String,
    #[serde(default)]
    details: String,
    status: String,
    priority: String,
    #[serde(default)]
    target_date: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    links: Vec<String>,
    source: String,
}
#[derive(Serialize)]
struct Receipt {
    batch_id: String,
    digest: String,
    record_count: usize,
    created_at: String,
}
#[derive(Serialize)]
struct Preview {
    batch_id: String,
    digest: String,
    record_count: usize,
    records: Vec<Record>,
    duplicate_ids: Vec<String>,
    possible_title_matches: Vec<String>,
    already_imported: bool,
}

fn failure(status: StatusCode, code: &'static str) -> Response {
    (status, Json(json!({"error": code}))).into_response()
}
fn valid_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    value == value.to_ascii_lowercase()
        && bytes.len() == 36
        && [8, 13, 18, 23].iter().all(|index| bytes[*index] == b'-')
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| [8, 13, 18, 23].contains(&index) || byte.is_ascii_hexdigit())
}
fn validate(envelope: &Envelope) -> Result<(), &'static str> {
    if envelope.schema_version != 1 {
        return Err("unsupported_schema_version");
    }
    if !valid_uuid(&envelope.batch_id) {
        return Err("invalid_batch_id");
    }
    if OffsetDateTime::parse(&envelope.created_at, &Rfc3339).is_err() {
        return Err("invalid_created_at");
    }
    if envelope.records.is_empty() || envelope.records.len() > MAX_RECORDS {
        return Err("invalid_record_count");
    }
    let mut ids = std::collections::HashSet::new();
    for record in &envelope.records {
        if !valid_uuid(&record.id) || !ids.insert(&record.id) {
            return Err("invalid_or_duplicate_record_id");
        }
        if record.kind != "task"
            && record.kind != "resource"
            && record.kind != "opportunity"
            && record.kind != "note"
        {
            return Err("invalid_record_kind");
        }
        if record.status != "open"
            && record.status != "in_progress"
            && record.status != "blocked"
            && record.status != "done"
        {
            return Err("invalid_record_status");
        }
        if record.priority != "low" && record.priority != "normal" && record.priority != "high" {
            return Err("invalid_record_priority");
        }
        if record.title.trim().is_empty()
            || record.title.chars().count() > 120
            || record.summary.trim().is_empty()
            || record.summary.chars().count() > 500
            || record.details.chars().count() > 4000
            || record.source.trim().is_empty()
            || record.source.chars().count() > 200
        {
            return Err("invalid_record_text");
        }
        if record
            .location
            .as_ref()
            .is_some_and(|value| value.chars().count() > 200)
        {
            return Err("invalid_location");
        }
        if record.links.len() > 10 {
            return Err("too_many_links");
        }
        for link in &record.links {
            let Ok(url) = url::Url::parse(link) else {
                return Err("invalid_link");
            };
            if url.scheme() != "https" || url.host_str().is_none() {
                return Err("invalid_link");
            }
        }
        if record.target_date.as_ref().is_some_and(|value| {
            Date::parse(
                value,
                &time::format_description::parse_borrowed::<1>("[year]-[month]-[day]")
                    .expect("static date format"),
            )
            .is_err()
        }) {
            return Err("invalid_target_date");
        }
    }
    Ok(())
}
fn digest(envelope: &Envelope) -> Result<String, serde_json::Error> {
    let bytes = serde_json::to_vec(envelope)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

async fn owner(
    session: &Session,
    headers: &HeaderMap,
    state: &AppState,
    write: bool,
) -> Result<String, Box<Response>> {
    let member = auth::require_api_member(session)
        .await
        .map_err(|_| Box::new(failure(StatusCode::UNAUTHORIZED, "authentication_required")))?;
    let id = member
        .id
        .filter(|id| *id > 0)
        .ok_or_else(|| Box::new(failure(StatusCode::UNAUTHORIZED, "member_id_unavailable")))?;
    let cross_site = headers
        .get("sec-fetch-site")
        .is_some_and(|value| value != "same-origin" && value != "none");
    let invalid_origin = headers.get(header::ORIGIN).is_some_and(|origin| {
        let expected = state
            .github
            .as_ref()
            .map(|github| github.redirect_url.url().origin().ascii_serialization());
        origin
            .to_str()
            .ok()
            .zip(expected.as_deref())
            .is_none_or(|(actual, expected)| actual != expected)
    });
    if cross_site || invalid_origin {
        return Err(Box::new(failure(
            StatusCode::FORBIDDEN,
            "same_origin_required",
        )));
    }
    if write {
        let expected = session.get::<String>(CSRF).await.ok().flatten();
        let actual = headers
            .get("x-ai-intake-csrf")
            .and_then(|value| value.to_str().ok());
        if expected.as_deref().zip(actual).is_none_or(|(a, b)| a != b) {
            return Err(Box::new(failure(StatusCode::FORBIDDEN, "csrf_required")));
        }
    }
    Ok(format!("github-{id}"))
}
async fn page(session: Session) -> Response {
    if let Err(error) = auth::require_page_member(&session).await {
        return error.into_response();
    }
    Html(include_str!("../static/ai-intake.html")).into_response()
}
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/command/ai-intake", get(page))
        .route("/api/ai-intake", get(list))
        .route("/api/ai-intake/imports", get(imports))
        .route("/api/ai-intake/validate", post(validate_file))
        .route("/api/ai-intake/import", post(import_file))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(tower_http::limit::RequestBodyLimitLayer::new(MAX_BODY))
}
async fn list(State(state): State<AppState>, session: Session, headers: HeaderMap) -> Response {
    let owner = match owner(&session, &headers, &state, false).await {
        Ok(value) => value,
        Err(error) => return *error,
    };
    let Some(pool) = state.ai_intake.pool() else {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    };
    let rows = match sqlx::query(
        "SELECT document FROM gyliber_ai_intake_records WHERE owner = $1 ORDER BY created_at DESC LIMIT 500",
    )
    .bind(&owner)
    .fetch_all(pool)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    };
    let records = rows
        .into_iter()
        .filter_map(|row| row.try_get::<String, _>("document").ok())
        .filter_map(|value| serde_json::from_str::<Record>(&value).ok())
        .collect::<Vec<_>>();
    let token = match session.get::<String>(CSRF).await {
        Ok(Some(token)) => token,
        Ok(None) => {
            let token = oauth2::CsrfToken::new_random().secret().clone();
            if session.insert(CSRF, &token).await.is_err() {
                return failure(StatusCode::SERVICE_UNAVAILABLE, "session_unavailable");
            }
            token
        }
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "session_unavailable"),
    };
    Json(json!({"csrf": token, "records": records})).into_response()
}
async fn imports(State(state): State<AppState>, session: Session, headers: HeaderMap) -> Response {
    let owner = match owner(&session, &headers, &state, false).await {
        Ok(value) => value,
        Err(error) => return *error,
    };
    let Some(pool) = state.ai_intake.pool() else {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    };
    let rows = match sqlx::query(
        "SELECT batch_id, digest, record_count, created_at
         FROM gyliber_ai_intake_imports WHERE owner = $1
         ORDER BY created_at DESC LIMIT 100",
    )
    .bind(&owner)
    .fetch_all(pool)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    };
    let receipts = rows
        .into_iter()
        .filter_map(|row| {
            let batch_id = row.try_get::<String, _>("batch_id").ok()?;
            let digest = row.try_get::<String, _>("digest").ok()?;
            let record_count = row.try_get::<i32, _>("record_count").ok()?.max(0) as usize;
            let created_at = row
                .try_get::<OffsetDateTime, _>("created_at")
                .ok()?
                .format(&Rfc3339)
                .ok()?;
            Some(Receipt {
                batch_id,
                digest,
                record_count,
                created_at,
            })
        })
        .collect::<Vec<_>>();
    Json(json!({"imports": receipts})).into_response()
}

async fn validate_file(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    input: Result<Json<Envelope>, JsonRejection>,
) -> Response {
    let owner = match owner(&session, &headers, &state, true).await {
        Ok(value) => value,
        Err(error) => return *error,
    };
    let Json(envelope) = match input {
        Ok(value) => value,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_json"),
    };
    if let Err(code) = validate(&envelope) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, code);
    }
    let digest = match digest(&envelope) {
        Ok(value) => value,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_json"),
    };
    let Some(pool) = state.ai_intake.pool() else {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    };
    let mut duplicate_ids = Vec::new();
    let mut possible_title_matches = Vec::new();
    for record in &envelope.records {
        let exists = sqlx::query(
            "SELECT 1 FROM gyliber_ai_intake_records WHERE owner = $1 AND record_id = $2",
        )
        .bind(&owner)
        .bind(&record.id)
        .fetch_optional(pool)
        .await;
        match exists {
            Ok(Some(_)) => duplicate_ids.push(record.id.clone()),
            Ok(None) => {}
            Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
        }
        let title = sqlx::query(
            "SELECT 1 FROM gyliber_ai_intake_records WHERE owner = $1 AND lower(title) = lower($2) LIMIT 1",
        )
        .bind(&owner)
        .bind(&record.title)
        .fetch_optional(pool)
        .await;
        match title {
            Ok(Some(_)) => possible_title_matches.push(record.title.clone()),
            Ok(None) => {}
            Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
        }
    }
    let prior = sqlx::query(
        "SELECT digest FROM gyliber_ai_intake_imports WHERE owner = $1 AND batch_id = $2",
    )
    .bind(&owner)
    .bind(&envelope.batch_id)
    .fetch_optional(pool)
    .await;
    let already_imported = match prior {
        Ok(Some(row)) => {
            if row.try_get::<String, _>("digest").ok().as_deref() != Some(digest.as_str()) {
                return failure(
                    StatusCode::CONFLICT,
                    "batch_id_reused_with_different_content",
                );
            }
            true
        }
        Ok(None) => false,
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    };
    if already_imported {
        duplicate_ids.clear();
        possible_title_matches.clear();
    }
    Json(Preview {
        batch_id: envelope.batch_id,
        digest,
        record_count: envelope.records.len(),
        records: envelope.records,
        duplicate_ids,
        possible_title_matches,
        already_imported,
    })
    .into_response()
}
async fn import_file(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    input: Result<Json<Envelope>, JsonRejection>,
) -> Response {
    let owner = match owner(&session, &headers, &state, true).await {
        Ok(value) => value,
        Err(error) => return *error,
    };
    let Json(envelope) = match input {
        Ok(value) => value,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_json"),
    };
    if let Err(code) = validate(&envelope) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, code);
    }
    let digest = match digest(&envelope) {
        Ok(value) => value,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_json"),
    };
    let Some(pool) = state.ai_intake.pool() else {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    };
    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    };
    if sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), 0)")
        .bind(&owner)
        .execute(&mut *tx)
        .await
        .is_err()
    {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    }
    let prior = sqlx::query(
        "SELECT digest, record_count, created_at FROM gyliber_ai_intake_imports WHERE owner = $1 AND batch_id = $2 FOR UPDATE",
    )
    .bind(&owner)
    .bind(&envelope.batch_id)
    .fetch_optional(&mut *tx)
    .await;
    match prior {
        Ok(Some(row)) => {
            let previous = row.try_get::<String, _>("digest").ok();
            if previous.as_deref() != Some(digest.as_str()) {
                return failure(
                    StatusCode::CONFLICT,
                    "batch_id_reused_with_different_content",
                );
            }
            let created: OffsetDateTime = match row.try_get("created_at") {
                Ok(value) => value,
                Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
            };
            let _ = tx.rollback().await;
            return Json(Receipt {
                batch_id: envelope.batch_id,
                digest,
                record_count: row.try_get::<i32, _>("record_count").unwrap_or(0).max(0) as usize,
                created_at: created.format(&Rfc3339).unwrap_or_default(),
            })
            .into_response();
        }
        Ok(None) => {}
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    }
    let current_count = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM gyliber_ai_intake_records WHERE owner = $1",
    )
    .bind(&owner)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(count) => count,
        Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
    };
    if current_count + envelope.records.len() as i64 > MAX_OWNER_RECORDS {
        return failure(StatusCode::CONFLICT, "owner_record_capacity_reached");
    }
    for record in &envelope.records {
        let document = match serde_json::to_string(record) {
            Ok(value) => value,
            Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_record"),
        };
        let result = sqlx::query(
            "INSERT INTO gyliber_ai_intake_records (owner, record_id, batch_id, document, title) VALUES ($1,$2,$3,$4,$5) ON CONFLICT (owner, record_id) DO NOTHING",
        )
        .bind(&owner)
        .bind(&record.id)
        .bind(&envelope.batch_id)
        .bind(document)
        .bind(&record.title)
        .execute(&mut *tx)
        .await;
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => return failure(StatusCode::CONFLICT, "duplicate_record_id"),
            Err(_) => return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable"),
        }
    }
    let result = sqlx::query(
        "INSERT INTO gyliber_ai_intake_imports (owner, batch_id, digest, record_count) VALUES ($1,$2,$3,$4)",
    )
    .bind(&owner)
    .bind(&envelope.batch_id)
    .bind(&digest)
    .bind(envelope.records.len() as i32)
    .execute(&mut *tx)
    .await;
    if result.is_err() {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    }
    if tx.commit().await.is_err() {
        return failure(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable");
    }
    Json(Receipt {
        batch_id: envelope.batch_id,
        digest,
        record_count: envelope.records.len(),
        created_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    })
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::{Envelope, validate};
    #[test]
    fn rejects_unsupported_schema_and_empty_batches() {
        let value = serde_json::json!({"schema_version":2,"batch_id":"c55c2e1e-31c9-4d3f-9c5c-1f0c7c7c10d4","created_at":"2026-12-22T09:00:00+02:00","records":[]});
        let envelope: Envelope = serde_json::from_value(value).unwrap();
        assert_eq!(validate(&envelope), Err("unsupported_schema_version"));
    }
    #[test]
    fn validates_a_well_formed_record() {
        let value = serde_json::json!({"schema_version":1,"batch_id":"c55c2e1e-31c9-4d3f-9c5c-1f0c7c7c10d4","created_at":"2026-12-22T09:00:00+02:00","records":[{"id":"2bd93d6e-7d35-4a7a-84d5-8bb2a8f0e4ad","kind":"task","title":"Review resources","summary":"Identify available resources.","details":"","status":"open","priority":"high","target_date":null,"location":null,"links":[],"source":"Agreed conversation"}]});
        let envelope: Envelope = serde_json::from_value(value).unwrap();
        assert_eq!(validate(&envelope), Ok(()));
    }
}

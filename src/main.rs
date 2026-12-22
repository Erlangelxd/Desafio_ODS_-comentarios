use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderValue, Method, StatusCode, header},
    response::{Html, IntoResponse},
    routing::get,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{
    FromRow, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::{env, str::FromStr, time::Duration};
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    database: PgPool,
    comments_enabled: bool,
}

#[derive(Debug, Deserialize)]
struct NewComment {
    author_name: String,
    message: String,
    #[serde(default)]
    website: String,
}

#[derive(Debug, Deserialize)]
struct ListParams {
    page: Option<u64>,
    limit: Option<u16>,
}

#[derive(Debug, Serialize, FromRow)]
struct Comment {
    id: i64,
    author_name: String,
    message: String,
    is_approved: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct Pagination {
    page: u64,
    limit: u16,
    has_more: bool,
}

#[derive(Debug, Serialize)]
struct CommentsPage {
    data: Vec<Comment>,
    pagination: Pagination,
}

struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: &'static str,
}

impl ApiError {
    fn new(status: StatusCode, code: &'static str, message: &'static str) -> Self {
        Self { status, code, message }
    }

    fn database() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unavailable",
            "No se pudo completar la solicitud. Inténtalo de nuevo en unos minutos.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({
                "error": {
                    "code": self.code,
                    "message": self.message
                }
            })),
        )
            .into_response()
    }
}

fn config_error(message: &'static str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message)
}

fn comments_enabled() -> Result<bool, std::io::Error> {
    match env::var("COMMENTS_ENABLED") {
        Ok(value) if value.trim().eq_ignore_ascii_case("true") => Ok(true),
        Ok(value) if value.trim().eq_ignore_ascii_case("false") => Ok(false),
        Ok(_) => Err(config_error("COMMENTS_ENABLED debe ser true o false")),
        Err(env::VarError::NotPresent) => Ok(true),
        Err(_) => Err(config_error("No se pudo leer COMMENTS_ENABLED")),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let database_url = env::var("DATABASE_URL")
        .map_err(|_| config_error("Falta la variable DATABASE_URL"))?;
    let connection_options = PgConnectOptions::from_str(&database_url)
        .map_err(|_| config_error("DATABASE_URL no tiene un formato válido"))?
        .statement_cache_capacity(0)
        .application_name("desafio-ods-comentarios");

    let database = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .connect_lazy_with(connection_options);

    let allowed_origins = env::var("ALLOWED_ORIGIN")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(HeaderValue::from_str)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| config_error("ALLOWED_ORIGIN debe contener orígenes válidos"))?;

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
        .max_age(Duration::from_secs(600));

    let state = AppState {
        database,
        comments_enabled: comments_enabled()?,
    };

    let api = Router::new()
        .route("/comments", get(list_comments).post(create_comment))
        .with_state(state.clone())
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(cors);

    let app = Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/assets/styles.css", get(hoja_estilos))
        .route("/assets/app.js", get(script_formulario))
        .route("/img/logo.jpg", get(logo))
        .route("/img/foto_grupal.jpg", get(foto_grupal))
        .nest("/api", api)
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http());

    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_owned())
        .parse::<u16>()
        .map_err(|_| config_error("PORT debe ser un número de puerto válido"))?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;

    tracing::info!("Servidor HTTP escuchando en el puerto configurado");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn hoja_estilos() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../public/assets/styles.css"),
    )
}

async fn script_formulario() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../public/assets/app.js"),
    )
}

async fn logo() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/jpeg")],
        include_bytes!("../public/img/logo.jpg").to_vec(),
    )
}

async fn foto_grupal() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/jpeg")],
        include_bytes!("../public/img/foto_grupal.jpg").to_vec(),
    )
}

async fn home(State(state): State<AppState>) -> Html<String> {
    let closed_state = if state.comments_enabled {
        String::new()
    } else {
        r#"<aside class="notice notice--closed" role="status">
          <strong>Recepción temporalmente cerrada</strong>
          <span>Por ahora no estamos recibiendo comentarios. Vuelve a intentarlo más adelante.</span>
        </aside>"#
            .to_owned()
    };
    let form_disabled = if state.comments_enabled { "" } else { " disabled" };

    let page = include_str!("../public/index.html")
        .replace("{{COMMENTS_ENABLED}}", if state.comments_enabled { "true" } else { "false" })
        .replace("{{COMMENTS_STATUS}}", &closed_state)
        .replace("{{FORM_DISABLED}}", form_disabled);

    Html(page)
}

async fn list_comments(
    State(state): State<AppState>,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(params) = params.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_pagination",
            "Los parámetros page y limit deben ser números válidos.",
        )
    })?;

    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let offset = page
        .saturating_sub(1)
        .saturating_mul(u64::from(limit))
        .min(i64::MAX as u64) as i64;

    let mut comments = sqlx::query_as::<_, Comment>(
        r#"
        SELECT id, author_name, message, is_approved, created_at
        FROM comments
        WHERE is_approved = TRUE
        ORDER BY created_at DESC, id DESC
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(i64::from(limit) + 1)
    .bind(offset)
    .fetch_all(&state.database)
    .await
    .map_err(|error| {
        tracing::error!(error = %error, "Falló la consulta de comentarios en PostgreSQL");
        ApiError::database()
    })?;

    let has_more = comments.len() > usize::from(limit);
    comments.truncate(usize::from(limit));

    Ok(Json(CommentsPage {
        data: comments,
        pagination: Pagination {
            page,
            limit,
            has_more,
        },
    }))
}

async fn create_comment(
    State(state): State<AppState>,
    payload: Result<Json<NewComment>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    if !state.comments_enabled {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "comments_closed",
            "La recepción de comentarios está cerrada temporalmente.",
        ));
    }

    let Json(payload) = payload.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_json",
            "Envía un comentario válido en formato JSON.",
        )
    })?;

    // El honeypot responde como un envío aceptado, pero no persiste el contenido.
    if !payload.website.trim().is_empty() {
        return Ok((
            StatusCode::CREATED,
            Json(serde_json::json!({ "message": "Comentario recibido." })),
        ));
    }

    let author_name = payload.author_name.trim();
    let message = payload.message.trim();
    let author_length = author_name.chars().count();
    let message_length = message.chars().count();

    if !(1..=80).contains(&author_length) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_author_name",
            "El nombre debe tener entre 1 y 80 caracteres y no puede quedar vacío.",
        ));
    }

    if !(3..=600).contains(&message_length) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_message",
            "El comentario debe tener entre 3 y 600 caracteres y no puede quedar vacío.",
        ));
    }

    let comment = sqlx::query_as::<_, Comment>(
        r#"
        INSERT INTO comments (author_name, message)
        VALUES ($1, $2)
        RETURNING id, author_name, message, is_approved, created_at
        "#,
    )
    .bind(author_name)
    .bind(message)
    .fetch_one(&state.database)
    .await
    .map_err(|error| {
        tracing::error!(error = %error, "Falló el guardado de un comentario en PostgreSQL");
        ApiError::database()
    })?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "data": comment,
            "message": "Comentario recibido. ¡Gracias por compartirlo!"
        })),
    ))
}

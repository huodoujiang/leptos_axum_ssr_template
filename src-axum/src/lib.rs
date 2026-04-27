use std::{
    any::Any,
    panic,
    path::{Path, PathBuf},
    sync::OnceLock,
    thread,
};

use axum::{
    Json,
    extract::{FromRequest, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::fs;
use tracing_appender::{non_blocking, non_blocking::WorkerGuard, rolling};
use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

mod routes;

pub fn init_logger() -> Vec<WorkerGuard> {
    let dir_name = "logs";
    let sys_file = rolling::daily(dir_name, "sys.log");
    let timer = fmt::time::ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_string());

    let base_level = if cfg!(debug_assertions) {
        "debug"
    } else {
        "info"
    };
    let default_filter = EnvFilter::try_new(format!("{},forward=off", base_level))
        .unwrap_or_else(|_| EnvFilter::new(base_level));

    let (console_nb, console_guard) = non_blocking(std::io::stdout());
    let (sys_nb, sys_guard) = non_blocking(sys_file);

    let console_layer = fmt::layer()
        .with_writer(console_nb)
        .with_target(true)
        .with_timer(timer.clone())
        .with_filter(default_filter.clone());

    let sys_layer = fmt::layer()
        .with_ansi(false)
        .with_writer(sys_nb)
        .with_target(true)
        .with_timer(timer.clone())
        .with_filter(default_filter);

    tracing_subscriber::registry()
        .with(console_layer)
        .with(sys_layer)
        .init();

    vec![console_guard, sys_guard]
}

pub fn refactor_panic() {
    panic::set_hook(Box::new(|info| {
        let thread = thread::current();
        let thread_name = thread.name().unwrap_or("unknown thread");

        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };
        eprintln!(
            "\n==================== PANIC OCCURRED ====================\n\
             Thread: {}\n\
             Message: {}\n\
             =======================================================\n",
            thread_name, msg
        );
    }));
}

#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(LocalError))]
pub struct AppJson<T>(pub T);

#[derive(Debug)]
pub enum LocalError {
    JsonError(JsonRejection),
    Custom(String),
}

impl From<anyhow::Error> for LocalError {
    fn from(value: anyhow::Error) -> Self {
        tracing::error!(root_err = value.root_cause().to_string());
        LocalError::Custom(value.to_string())
    }
}

impl IntoResponse for LocalError {
    fn into_response(self) -> Response {
        let err_s = match self {
            LocalError::JsonError(e) => e.to_string(),
            LocalError::Custom(e) => e,
        };
        (StatusCode::INTERNAL_SERVER_ERROR, err_s).into_response()
    }
}

pub enum AppResponse<T: Serialize> {
    Json(T),
    Str(String),
}

pub fn response_to_json<T: Serialize>(data: T) -> Result<AppResponse<T>, LocalError> {
    Ok(AppResponse::Json(data))
}
pub fn response_to_str(data: impl Into<String>) -> Result<AppResponse<String>, LocalError> {
    Ok(AppResponse::Str(data.into()))
}

impl<T: Serialize> IntoResponse for AppResponse<T> {
    fn into_response(self) -> Response {
        match self {
            AppResponse::Json(data) => (StatusCode::OK, Json(data)).into_response(),
            AppResponse::Str(data) => (StatusCode::OK, data).into_response(),
        }
    }
}

pub fn handle_panic(err: Box<dyn Any + Send + 'static>) -> Response {
    let details = if let Some(s) = err.downcast_ref::<&str>() {
        *s
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.as_str()
    } else {
        "Unknown panic message"
    };
    LocalError::Custom(details.to_string()).into_response()
}

#[derive(Clone)]
pub struct AppState {
    pub db_pool: PgPool,
}

pub async fn init_db(db_url: &str) -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(db_url)
        .await
        .expect(format!("数据库连接失败 {}", db_url).as_str());
    pool
}

#[derive(Debug, Clone, Deserialize)]
pub struct App {
    pub port: u16,
    pub db_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app: App,
}

impl AppConfig {
    pub async fn load() -> anyhow::Result<Self> {
        let mut path = PathBuf::from("config.toml");
        if cfg!(debug_assertions) {
            path.set_file_name("config.dev.toml");
        }
        Self::from_path(path).await
    }
    async fn from_path(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let context = fs::read_to_string(path).await?;
        let config: AppConfig = toml::from_str(&context)?;
        Ok(config)
    }
}

pub static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

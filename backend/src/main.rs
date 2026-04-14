use axum::{Router, routing::get};
use backend::{
    APP_CONFIG, AppConfig, AppResponse, AppState, LocalError, handle_panic, init_db, init_logger,
    refactor_panic, response_to_str,
};
use tower_http::{
    catch_panic::CatchPanicLayer,
    services::{ServeDir, ServeFile},
};
use tracing::info;

async fn test() -> Result<AppResponse<String>, LocalError> {
    response_to_str("runing!")
}

#[tokio::main]
async fn main() {
    refactor_panic();
    let _logger = init_logger();

    let config = AppConfig::load().await.expect("缺少配置文件");
    let _ = APP_CONFIG.set(config.clone());

    let pool = init_db(&config.app.db_url).await;
    info!("数据库连接成功");

    let static_files = ServeDir::new("dist").not_found_service(ServeFile::new("dist/index.html"));
    info!("后端服务启动中.");
    let app = Router::new()
        .route("/api", get(test))
        .fallback_service(static_files)
        .layer(CatchPanicLayer::custom(handle_panic))
        .with_state(AppState {
            db_pool: pool.clone(),
        });
    let addr = format!("0.0.0.0:{}", config.app.port.clone());
    info!("🚀启动成功,访问地址:http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

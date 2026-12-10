use std::env;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("taskhub=info,tower_http=info").init();
    let addr = env::var("TASKHUB_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let db_path = env::var("TASKHUB_DB").unwrap_or_else(|_| "taskhub.db".into());

    let state = AppState::open(&db_path)?;
    let app = app(state).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on {addr}, database {db_path}");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.ok();
            tracing::info!("shutting down");
        })
        .await?;
    Ok(())
}
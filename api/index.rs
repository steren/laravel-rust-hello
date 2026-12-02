use laravel::http::middleware::TrustHosts;
use laravel::prelude::*;
use tower::ServiceBuilder;
use vercel_runtime::axum::VercelLayer;

#[tokio::main]
async fn main() -> Result<(), vercel_runtime::Error> {
    let app = Application::configure()
        .with_middleware(|middleware, _| {
            middleware.trust_proxies(["*"]);
            middleware.remove::<TrustHosts>();
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.get("/{name?}", async |Params(name): Params<Option<String>>| {
                    format!("Hello, {}!", name.as_deref().unwrap_or("world"))
                });
            });
        })
        .try_create()?;

    app.boot().await?;

    let service = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(app.into_router());

    vercel_runtime::run(service).await
}

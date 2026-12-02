use std::process::ExitCode;

use laravel::http::middleware::TrustHosts;
use laravel::prelude::*;

fn main() -> ExitCode {
    Application::configure()
        .with_config(|config, env| {
            if let Some(port) = env.get::<u16>("PORT") {
                config.server.port = port;
            }
        })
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
        .run()
}

use laravel::foundation::ApplicationBuilder;
use laravel::head::Head;
use laravel::{Application, inertia};

use crate::routes;

struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_head(|head, _| {
            head.defaults(Head::new().title("Horizon · Laravel Rust"));
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

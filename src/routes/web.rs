use laravel::prelude::*;

use crate::http::handlers::{landscapes, wallpapers};

pub fn routes(route: &mut Router) {
    route.get("/", landscapes::index);
    route.get("/scene/{theme}/{seed}", landscapes::show);
    route.get("/art/{theme}/{seed}", wallpapers::show);
    route.get("/art/{theme}/{seed}/download", wallpapers::download);
}

use laravel::http::Download;
use laravel::prelude::*;

use crate::actions::landscape::{self, Theme};

pub async fn show(Params((theme, seed)): Params<(Theme, u32)>) -> laravel::Result<Response> {
    Ok(Response::new(landscape::render(theme, seed)?)
        .with_header("content-type", "image/svg+xml")
        .with_header("cache-control", "private, max-age=3600"))
}

pub async fn download(Params((theme, seed)): Params<(Theme, u32)>) -> laravel::Result<Download> {
    Ok(Download::new(
        format!("horizon-{seed}.svg"),
        landscape::render(theme, seed)?,
    )
    .content_type("image/svg+xml"))
}

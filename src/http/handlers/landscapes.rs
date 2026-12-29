use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::landscape::Theme;

pub async fn index() -> Page {
    page(Theme::Amber, 2417)
}

pub async fn show(Params((theme, seed)): Params<(Theme, u32)>) -> Page {
    page(theme, seed)
}

fn page(theme: Theme, seed: u32) -> Page {
    let next = seed.wrapping_add(rand::random_range(1..=u32::MAX));
    inertia::render("Horizon", props! { theme, seed, next })
}

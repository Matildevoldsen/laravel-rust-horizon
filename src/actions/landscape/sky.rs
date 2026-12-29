use std::fmt::{self, Write};

use rand::prelude::*;

use super::{Palette, SHORE, WIDTH};

pub fn draw(
    svg: &mut String,
    palette: &Palette,
    rng: &mut StdRng,
    sun: i32,
    night: bool,
) -> fmt::Result {
    let y = rng.random_range(205..317);
    let radius = rng.random_range(85..132);
    write!(
        svg,
        r#"<rect width="1600" height="{SHORE}" fill="url(#sky)"/><circle cx="{sun}" cy="{y}" r="420" fill="url(#glow)"/>"#
    )?;

    if night {
        let mut stars = StdRng::seed_from_u64(sun as u64);
        for _ in 0..185 {
            let (x, y) = (stars.random_range(0..WIDTH), stars.random_range(0..355));
            let radius = stars.random_range(4..18);
            write!(
                svg,
                r#"<circle cx="{x}" cy="{y}" r="{:.1}" fill="white" opacity=".65"/>"#,
                radius as f32 / 10.
            )?;
        }
    }
    write!(
        svg,
        r#"<circle cx="{sun}" cy="{y}" r="{radius}" fill="{}"/>"#,
        palette.sun
    )?;

    write!(svg, r#"<g fill="{}" opacity=".27">"#, palette.sun)?;
    for _ in 0..13 {
        let x = rng.random_range(-200..WIDTH);
        let y = rng.random_range(100..392);
        let length = rng.random_range(80..420);
        let height = rng.random_range(3..14);
        write!(
            svg,
            r#"<path d="M{x} {y}l{} -{height} {} {height}Z"/>"#,
            length / 3,
            2 * length / 3
        )?;
    }
    svg.push_str("</g>");

    let anchor = sun + if sun > 810 { -275 } else { 235 };
    let altitude = y - rng.random_range(55..118);
    write!(svg, r#"<g fill="{}">"#, palette.ridges[3])?;
    for i in 0..6i32 {
        let x = anchor + i * 37 + rng.random_range(-7..7);
        let y = altitude + (i - 2).abs() * 15 + rng.random_range(-12..16);
        let scale = rng.random_range(45..118) as f32 / 100.;
        write!(
            svg,
            r#"<path transform="translate({x} {y}) scale({scale})" d="M-15-5Q-4-5 0 0Q5-9 17-8Q6-6 0 5Q-5-2-15-5Z"/>"#
        )?;
    }
    svg.push_str("</g>");
    Ok(())
}

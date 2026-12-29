use std::fmt::{self, Write};

use rand::prelude::*;

use super::{Palette, SHORE, WIDTH};

pub fn draw(svg: &mut String, palette: &Palette, rng: &mut StdRng, sun: i32) -> fmt::Result {
    write!(
        svg,
        r#"<rect y="{SHORE}" width="1600" height="347" fill="url(#water)"/>
    <ellipse cx="{sun}" cy="{SHORE}" rx="470" ry="380" fill="url(#glow)"/>"#
    )?;

    for (colour, opacity) in [(palette.ridges[2], ".22"), (palette.sun, ".35")] {
        write!(svg, r#"<g fill="{colour}" opacity="{opacity}">"#)?;
        for _ in 0..185 {
            let y = rng.random_range(SHORE..900);
            let x = rng.random_range(-120..WIDTH);
            let length = rng.random_range(12..110) * (y - SHORE + 220) / 260;
            let height = 1 + (y - SHORE) / 140;
            write!(
                svg,
                r#"<path d="M{x} {y}l{length} -{height}h{}l-{} {height}Z"/>"#,
                length / 3,
                length / 2
            )?;
        }
        svg.push_str("</g>");
    }

    write!(svg, r#"<g fill="{}">"#, palette.sun)?;
    for _ in 0..155 {
        let depth = rng.random_range(1..346);
        let y = SHORE + depth;
        let width = 90 + depth / 4;
        let x = sun + rng.random_range(-width..width);
        let distance = (x - sun).abs();
        let length = rng.random_range(10..90) * (width - distance + 25) / width;
        let height = 1 + depth / 105;
        let opacity = rng.random_range(32..92);
        write!(
            svg,
            r#"<path d="M{} {y}l{} -{height}h{}l-{} {height}Z" opacity=".{opacity}"/>"#,
            x - length / 2,
            length / 5,
            length * 4 / 5,
            length / 3
        )?;
    }
    svg.push_str("</g>");
    Ok(())
}

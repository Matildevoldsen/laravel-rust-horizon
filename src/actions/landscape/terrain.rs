use std::fmt::{self, Write};

use rand::prelude::*;

use super::{Palette, SHORE, WIDTH};

pub fn mountains(svg: &mut String, palette: &Palette, rng: &mut StdRng, sun: i32) -> fmt::Result {
    svg.push_str(r#"<g id="mountains">"#);
    for (layer, colour) in palette.ridges[..4].iter().enumerate() {
        let depth = layer as i32;
        write!(svg, r#"<path fill="{colour}" d="M0 {SHORE}"#)?;
        let mut y = 0;
        for x in (0..=WIDTH).step_by(100) {
            let distance = (x - sun).abs().min(760);
            let height = 403 + depth * 47 - distance * (7 - depth) / 26
                + rng.random_range(-58..41) / (depth + 1);
            if x == 0 {
                write!(svg, "L0 {height}")?;
            } else {
                ridge(svg, rng, x - 100, y, height, 100, 36 - depth * 8)?;
            }
            y = height;
        }
        write!(svg, r#"L1600 {SHORE}Z"/>"#)?;
    }
    svg.push_str("</g>");
    Ok(())
}

fn ridge(
    svg: &mut String,
    rng: &mut StdRng,
    x: i32,
    left: i32,
    right: i32,
    width: i32,
    roughness: i32,
) -> fmt::Result {
    if width <= 4 {
        return write!(svg, "L{} {right}", x + width);
    }
    let half = width / 2;
    let middle = (left + right) / 2 + rng.random_range(-roughness..=roughness);
    let variation = roughness * 3 / 5;
    ridge(svg, rng, x, left, middle, half, variation)?;
    ridge(svg, rng, x + half, middle, right, width - half, variation)
}

pub fn foreground(svg: &mut String, palette: &Palette, rng: &mut StdRng) -> fmt::Result {
    for (side, bottom, width, height, layer) in [
        (false, 575, 790, 96, 3),
        (true, 614, 580, 156, 3),
        (false, 714, 551, 168, 4),
        (true, 830, 552, 245, 4),
        (false, 950, 747, 223, 4),
    ] {
        let transform = if side {
            "translate(1600 0) scale(-1 1)"
        } else {
            ""
        };
        let colour = palette.ridges[layer];
        write!(
            svg,
            r#"<g fill="{colour}" transform="{transform}"><path d="M0 {bottom}"#
        )?;
        let mut trees = String::new();
        let mut x = 0;
        while x < width {
            let slope = (width - x) as f32 / width as f32;
            let y = bottom - ((height as f32) * slope.powf(1.6)) as i32 - rng.random_range(1..7);
            let size = (slope * rng.random_range(0.20..1.25) * (height as f32) + 6.) / 100.;
            write!(svg, "L{x} {y}")?;
            write!(
                trees,
                r##"<use href="#fir" transform="translate({x} {}) scale({:.2} {size:.2})"/>"##,
                y + 4,
                size * 0.72
            )?;
            x += rng.random_range(4..12);
        }
        write!(svg, r#"L{width} {bottom}Z"/>{trees}</g>"#)?;
    }
    Ok(())
}

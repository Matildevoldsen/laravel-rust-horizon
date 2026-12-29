mod palette;
mod sky;
mod terrain;
mod water;

use std::fmt::{self, Write};

use palette::Palette;
pub use palette::Theme;
use rand::prelude::*;

const WIDTH: i32 = 1600;
const SHORE: i32 = 553;

pub fn render(theme: Theme, seed: u32) -> Result<String, fmt::Error> {
    let mut rng = StdRng::seed_from_u64(u64::from(seed));
    let palette = theme.palette();
    let sun = rng.random_range(590..1100);
    let mut svg = String::with_capacity(90_000);

    write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 1600 900">
<title>Horizon · Landscape {seed}</title><defs>"##
    )?;
    gradient(&mut svg, "sky", palette.sky)?;
    gradient(&mut svg, "water", palette.lake)?;
    write!(
        svg,
        r##"<radialGradient id="glow"><stop stop-color="{}" stop-opacity=".6"/><stop offset="1" stop-color="{}" stop-opacity="0"/></radialGradient>
<filter id="noise" x="0" y="0" width="100%" height="100%">
<feTurbulence type="fractalNoise" baseFrequency=".62" numOctaves="3" stitchTiles="stitch"/>
<feColorMatrix type="saturate" values="0"/>
</filter>
<pattern id="paper" width="200" height="200" patternUnits="userSpaceOnUse"><rect width="200" height="200" filter="url(#noise)"/></pattern>
<path id="fir" d="M-1 0V-11L-18-9-12-15-17-15-7-26-15-23-9-31-14-30-6-43-12-40-5-54-10-51-4-66-8-63-3-78-6-75 0-100 5-78 3-80 8-61 4-65 11-48 6-53 13-38 7-41 15-27 9-30 17-20 9-22 19-9 2-12 2 0Z"/>
</defs>"##,
        palette.sun, palette.sun
    )?;

    sky::draw(&mut svg, &palette, &mut rng, sun, theme == Theme::Indigo)?;
    terrain::mountains(&mut svg, &palette, &mut rng, sun)?;
    water::draw(&mut svg, &palette, &mut rng, sun)?;
    terrain::foreground(&mut svg, &palette, &mut rng)?;
    svg.push_str(r##"<rect width="1600" height="900" fill="url(#paper)" opacity=".22" style="mix-blend-mode:soft-light"/></svg>"##);
    Ok(svg)
}

fn gradient(svg: &mut String, name: &str, colours: [&str; 3]) -> fmt::Result {
    let [top, middle, bottom] = colours;
    write!(
        svg,
        r#"<linearGradient id="{name}" x1="0" x2="0" y1="0" y2="1">
    <stop stop-color="{top}"/><stop offset=".55" stop-color="{middle}"/><stop offset="1" stop-color="{bottom}"/>
    </linearGradient>"#
    )
}

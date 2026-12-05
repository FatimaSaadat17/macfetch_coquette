pub mod ascii;
pub mod constants;
pub mod segments;
mod theme;
pub mod utils;

use colored::{ColoredString, Colorize};
use theme::{PINK, ROSE};

pub fn render(logo: &str, segments: Vec<fn() -> ColoredString>) {
    let logo = ascii::generate_logo(logo);
    let logo_width = logo.iter().map(|(line, _)| line.len()).max().unwrap_or(0);

    for i in 0..logo.len().max(segments.len()) {
        let (line, color) = logo.get(i).copied().unwrap_or(("", None));
        let logo_line = match color {
            Some(pink) => pink.paint(line.bold()),
            None if !line.is_empty() => line.bold().to_string(),
            None => String::new(),
        };
        if let Some(segment) = segments.get(i) {
            let padding = logo_width - line.len() + 4;
            println!("{logo_line}{:padding$}{}", "", segment());
        } else {
            println!("{logo_line}");
        }
    }

    println!(
        "\n  {} {} {}\n",
        PINK.paint("🎀  ✦".normal()),
        ROSE.paint("777 Good luck is coming your way!".bold()),
        PINK.paint("✦  🎀".normal()),
    );
}

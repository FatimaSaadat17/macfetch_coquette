use colored::{control::SHOULD_COLORIZE, ColoredString, Colorize};
use std::env;

pub const ROSE: Pink = Pink(200, 71, 128, 168);
pub const PINK: Pink = Pink(224, 101, 154, 175);
pub const BLUSH: Pink = Pink(239, 144, 187, 211);

#[derive(Clone, Copy)]
pub struct Pink(pub u8, pub u8, pub u8, pub u8);

impl Pink {
    pub fn paint(self, text: ColoredString) -> String {
        let Self(r, g, b, index) = self;

        if matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit")) {
            text.truecolor(r, g, b).to_string()
        } else if SHOULD_COLORIZE.should_colorize()
            && env::var("TERM").is_ok_and(|term| term.contains("256color"))
        {
            format!("\x1b[38;5;{index}m{text}\x1b[0m")
        } else {
            text.magenta().to_string()
        }
    }
}

use ratatui::style::Color;

pub const BACKGROUND: Color = Color::Rgb(13, 0, 21);
pub const PRIMARY: Color = Color::Rgb(255, 0, 255);
pub const SECONDARY: Color = Color::Rgb(0, 255, 255);
pub const TERTIARY: Color = Color::Rgb(189, 147, 249);
pub const TEXT: Color = Color::Rgb(248, 248, 242);
pub const PINK: Color = Color::Rgb(255, 121, 198);
pub const SUCCESS: Color = Color::Rgb(80, 250, 123);
pub const DANGER: Color = Color::Rgb(255, 85, 85);
pub const DIM: Color = Color::Rgb(68, 71, 90);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_is_dark() {
        if let Color::Rgb(r, g, b) = BACKGROUND {
            assert!(r < 50 && g < 50 && b < 50, "background must be very dark");
        } else {
            panic!("BACKGROUND must be Color::Rgb");
        }
    }

    #[test]
    fn primary_is_magenta() {
        assert_eq!(PRIMARY, Color::Rgb(255, 0, 255));
    }
}

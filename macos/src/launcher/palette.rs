//! Color palettes for the launcher (0xRRGGBB). Light colors match the Windows launcher.

use objc2::rc::Retained;
use objc2_app_kit::NSColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonColors {
    pub top: u32,
    pub bottom: u32,
    pub border: u32,
    pub text: u32,
    pub sub: u32,
    pub grip: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub window_bg: u32,
    pub header_bg: u32,
    pub header_line: u32,
    pub header_text: u32,
    pub icon: u32,
    pub pin_on: u32,
    pub pin_off: u32,
    pub flat_hot: u32,
    pub flat_pressed: u32,
}

pub const LIGHT: Palette = Palette {
    window_bg: 0xEFF2F7,
    header_bg: 0xE7ECF4,
    header_line: 0xC5CEDC,
    header_text: 0x445066,
    icon: 0x2B3A55,
    pin_on: 0x0B63CE,
    pin_off: 0x5A667A,
    flat_hot: 0xDDE5F1,
    flat_pressed: 0xBFCBDE,
};

pub const DARK: Palette = Palette {
    window_bg: 0x1E222A,
    header_bg: 0x252A34,
    header_line: 0x383F4E,
    header_text: 0xAEB7C7,
    icon: 0xDCE2EE,
    pin_on: 0x4C9EFF,
    pin_off: 0x8E98AB,
    flat_hot: 0x323947,
    flat_pressed: 0x3F485A,
};

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK
    } else {
        LIGHT
    }
}

pub fn button_colors_themed(dark: bool, connected: bool, pressed: bool, hot: bool) -> ButtonColors {
    if dark {
        if connected {
            let (top, bottom, border) =
                if pressed { (0x1A3923, 0x142B1B, 0x347544) } else { (0x244B2F, 0x1A3823, 0x3F8A52) };
            return ButtonColors { top, bottom, border, text: 0xE4F7E8, sub: 0x9AD2A8, grip: 0x5AA86E };
        }
        let (top, bottom, border) = if pressed {
            (0x242934, 0x1D212A, 0x4A5468)
        } else if hot {
            (0x3C4354, 0x2E3442, 0x5B6780)
        } else {
            (0x323846, 0x262B36, 0x464F62)
        };
        return ButtonColors { top, bottom, border, text: 0xEEF1F6, sub: 0xA0AABF, grip: 0x68738A };
    }
    if connected {
        let (top, bottom, border) =
            if pressed { (0xB8E6B8, 0x7CC77C, 0x3E8E3E) } else { (0xDFF6DF, 0x9FDD9F, 0x4C9A4C) };
        return ButtonColors { top, bottom, border, text: 0x0F3D0F, sub: 0x2E6B2E, grip: 0x4C9A4C };
    }
    let (top, bottom, border) = if pressed {
        (0xC9D3E4, 0xAEBBD2, 0x5A6C8C)
    } else if hot {
        (0xFFFFFF, 0xE3E9F3, 0x6C7E9B)
    } else {
        (0xF4F7FB, 0xD5DDEA, 0x7A8AA5)
    };
    ButtonColors { top, bottom, border, text: 0x101A2B, sub: 0x5A667A, grip: 0x8A97AC }
}

pub fn color(rgb: u32) -> Retained<NSColor> {
    let c = |shift: u32| f64::from((rgb >> shift) & 0xFF) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(c(16), c(8), c(0), 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_wins_over_hover() {
        assert_eq!(button_colors_themed(false, true, false, true).top, 0xDFF6DF);
        assert_eq!(button_colors_themed(true, true, false, true).top, 0x244B2F);
    }

    #[test]
    fn pressed_wins_over_hover() {
        assert_eq!(button_colors_themed(false, false, true, true).top, 0xC9D3E4);
        assert_eq!(button_colors_themed(true, false, true, true).top, 0x242934);
    }

    #[test]
    fn idle_colors_match_windows() {
        let c = button_colors_themed(false, false, false, false);
        assert_eq!((c.top, c.bottom, c.border, c.text), (0xF4F7FB, 0xD5DDEA, 0x7A8AA5, 0x101A2B));
    }

    #[test]
    fn dark_palette_is_distinct_from_light() {
        assert_ne!(palette(true), palette(false));
        let l = button_colors_themed(false, false, false, false);
        let d = button_colors_themed(true, false, false, false);
        assert_ne!(l.top, d.top);
        assert_ne!(l.text, d.text);
        assert!(d.text > d.top, "dark mode text should be brighter than button background");
        assert!(l.text < l.top, "light mode text should be darker than button background");
    }
}

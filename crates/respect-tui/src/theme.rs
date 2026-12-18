use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    Speccy,
    Phosphor,
    Classic,
}

impl ThemeKind {
    pub fn name(self) -> &'static str {
        match self {
            ThemeKind::Speccy => "Speccy",
            ThemeKind::Phosphor => "Phosphor",
            ThemeKind::Classic => "Classic",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeKind::Speccy => ThemeKind::Phosphor,
            ThemeKind::Phosphor => ThemeKind::Classic,
            ThemeKind::Classic => ThemeKind::Speccy,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            // ZX Spectrum bright/normal ink & paper accents on deep black
            ThemeKind::Speccy => Palette {
                bg: Color::Rgb(12, 12, 18),
                cur_bg: Color::Rgb(36, 42, 64),
                key_fg: Color::Rgb(12, 12, 18),
                key_bg: Color::Rgb(0, 215, 215),     // Speccy Cyan
                active_lbl: Color::Rgb(215, 215, 0), // Speccy Yellow
                dim_lbl: Color::Rgb(185, 185, 195),
                warn_bg: Color::Rgb(215, 0, 0), // Speccy Red
                warn_fg: Color::Rgb(255, 255, 255),
                pc: Color::Rgb(0, 215, 0), // Speccy Green
                off: Color::Rgb(105, 110, 125),
                bytes: Color::Rgb(0, 215, 215),    // Speccy Cyan
                inst: Color::Rgb(225, 225, 230),   // Speccy White
                ext_inst: Color::Rgb(215, 0, 215), // Speccy Magenta ("new fancy bits")
                border: Color::Rgb(0, 165, 165),
                footer: Color::Rgb(215, 215, 0),
                status: Color::Rgb(175, 175, 185),
            },
            // P31 Green Phosphor CRT
            ThemeKind::Phosphor => Palette {
                bg: Color::Rgb(8, 16, 10),
                cur_bg: Color::Rgb(18, 48, 26),
                key_fg: Color::Rgb(8, 16, 10),
                key_bg: Color::Rgb(51, 255, 102),
                active_lbl: Color::Rgb(140, 255, 165),
                dim_lbl: Color::Rgb(38, 165, 72),
                warn_bg: Color::Rgb(180, 130, 0),
                warn_fg: Color::Rgb(8, 16, 10),
                pc: Color::Rgb(51, 255, 102),
                off: Color::Rgb(24, 110, 48),
                bytes: Color::Rgb(36, 195, 78),
                inst: Color::Rgb(85, 240, 120),
                ext_inst: Color::Rgb(190, 255, 195), // Extra-bright phosphor bloom
                border: Color::Rgb(28, 135, 58),
                footer: Color::Rgb(51, 255, 102),
                status: Color::Rgb(36, 180, 74),
            },
            // Classic DOS / Turbo / Midnight Commander style
            ThemeKind::Classic => Palette {
                bg: Color::Rgb(0, 0, 128),
                cur_bg: Color::Rgb(0, 128, 128),
                key_fg: Color::Rgb(0, 0, 0),
                key_bg: Color::Rgb(192, 192, 192),
                active_lbl: Color::Rgb(255, 255, 85),
                dim_lbl: Color::Rgb(192, 192, 192),
                warn_bg: Color::Rgb(170, 0, 0),
                warn_fg: Color::Rgb(255, 255, 85),
                pc: Color::Rgb(85, 255, 85),
                off: Color::Rgb(130, 150, 190),
                bytes: Color::Rgb(85, 255, 255),
                inst: Color::Rgb(255, 255, 255),
                ext_inst: Color::Rgb(255, 255, 85), // Bright Yellow highlight
                border: Color::Rgb(85, 255, 255),
                footer: Color::Rgb(255, 255, 85),
                status: Color::Rgb(192, 192, 192),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub cur_bg: Color,
    pub key_fg: Color,
    pub key_bg: Color,
    pub active_lbl: Color,
    pub dim_lbl: Color,
    pub warn_bg: Color,
    pub warn_fg: Color,
    pub pc: Color,
    pub off: Color,
    pub bytes: Color,
    pub inst: Color,
    pub ext_inst: Color,
    pub border: Color,
    pub footer: Color,
    pub status: Color,
}

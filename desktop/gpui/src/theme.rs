use gpui::{rgb, rgba, Hsla, Rgba};

/// Visual theme mode for the Casper GPUI desktop interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    /// Ghostly Neon-Grey dark theme.
    Ghost,
    /// Crisp White light theme.
    Light,
}

impl ThemeMode {
    /// Switch between Ghostly and Crisp White themes.
    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Ghost => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Ghost,
        }
    }

    /// Button label describing the active theme.
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Ghost => "Theme: Ghostly",
            ThemeMode::Light => "Theme: White",
        }
    }

    /// Resolve palette colors for the active theme.
    pub fn colors(self) -> ThemeColors {
        ThemeColors::for_mode(self)
    }
}

/// Complete color palette for Casper GPUI surfaces and typography.
#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub bg: Rgba,
    pub card: Rgba,
    pub card_elevated: Rgba,
    pub border: Rgba,
    pub accent_border: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
    pub highlight: Rgba,
    pub button_bg: Rgba,
    pub button_hover: Rgba,
    pub primary_bg: Rgba,
    pub primary_text: Rgba,
    pub success: Rgba,
    pub danger: Rgba,
    pub warning: Rgba,
    pub badge_bg: Hsla,
}

impl ThemeColors {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            // Ghostly Neon-Grey: #0e121a bg, #151b26 frosted card, #cbd5e1 neon-grey accent, #38bdf8 cyan highlight
            ThemeMode::Ghost => Self {
                bg: rgb(0x0e121a),
                card: rgba(0x151b26f0),
                card_elevated: rgb(0x1b2332),
                border: rgba(0xcbd5e144),
                accent_border: rgb(0xcbd5e1),
                text: rgb(0xf1f5f9),
                text_muted: rgb(0x94a3b8),
                accent: rgb(0xcbd5e1),
                highlight: rgb(0x38bdf8),
                button_bg: rgb(0x1e293b),
                button_hover: rgb(0x283548),
                primary_bg: rgb(0x38bdf8),
                primary_text: rgb(0x0e121a),
                success: rgb(0x34d399),
                danger: rgb(0xf87171),
                warning: rgb(0xfbbf24),
                badge_bg: rgba(0x38bdf824).into(),
            },
            // Crisp White: #f5f8fc bg, #ffffff card, #0f172a ink, #0284c7 accent
            ThemeMode::Light => Self {
                bg: rgb(0xf5f8fc),
                card: rgb(0xffffff),
                card_elevated: rgb(0xeef2f7),
                border: rgb(0xcbd5e1),
                accent_border: rgb(0x0284c7),
                text: rgb(0x0f172a),
                text_muted: rgb(0x475569),
                accent: rgb(0x0284c7),
                highlight: rgb(0x0284c7),
                button_bg: rgb(0xe2e8f0),
                button_hover: rgb(0xcbd5e1),
                primary_bg: rgb(0x0284c7),
                primary_text: rgb(0xffffff),
                success: rgb(0x059669),
                danger: rgb(0xdc2626),
                warning: rgb(0xd97706),
                badge_bg: rgba(0x0284c71a).into(),
            },
        }
    }
}

/// Compute WCAG 2.1 relative luminance for an sRGB color.
pub fn relative_luminance(color: Rgba) -> f32 {
    fn linearize(channel: f32) -> f32 {
        if channel <= 0.03928 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linearize(color.r) + 0.7152 * linearize(color.g) + 0.0722 * linearize(color.b)
}

/// Compute WCAG 2.1 contrast ratio between two sRGB colors.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_toggle_and_labels() {
        assert_eq!(ThemeMode::Ghost.label(), "Theme: Ghostly");
        assert_eq!(ThemeMode::Light.label(), "Theme: White");
        assert_eq!(ThemeMode::Ghost.toggle(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.toggle(), ThemeMode::Ghost);
    }

    #[test]
    fn ghost_theme_has_wcag_aa_contrast() {
        let c = ThemeMode::Ghost.colors();
        assert!(contrast_ratio(c.text, c.bg) >= 12.0);
        assert!(contrast_ratio(c.text, c.card) >= 10.0);
        assert!(contrast_ratio(c.primary_text, c.primary_bg) >= 7.0);
        assert!(contrast_ratio(c.highlight, c.bg) >= 7.0);
    }

    #[test]
    fn light_theme_has_wcag_aa_contrast() {
        let c = ThemeMode::Light.colors();
        assert!(contrast_ratio(c.text, c.bg) >= 12.0);
        assert!(contrast_ratio(c.text, c.card) >= 12.0);
        assert!(contrast_ratio(c.primary_text, c.primary_bg) >= 4.0);
        assert!(contrast_ratio(c.accent, c.card) >= 4.0);
    }
}

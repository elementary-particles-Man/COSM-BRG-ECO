//! Look-and-feel themes. The final form is X-window, but the appearance is
//! the user's choice: Windows or KDE. Themes are data, not code paths.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookFeel {
    Windows,
    Kde,
}

impl Default for LookFeel {
    fn default() -> Self { LookFeel::Windows }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub accent: String,
    pub corner_radius: u32,
    pub font: String,
    pub titlebar_height: u32,
}

pub fn theme_for(feel: LookFeel) -> Theme {
    match feel {
        LookFeel::Windows => Theme {
            name: "Windows".into(),
            accent: "#0078D4".into(),
            corner_radius: 8,
            font: "Segoe UI".into(),
            titlebar_height: 32,
        },
        LookFeel::Kde => Theme {
            name: "KDE".into(),
            accent: "#38BDF8".into(),
            corner_radius: 0,
            font: "Noto Sans".into(),
            titlebar_height: 28,
        },
    }
}

#[derive(Default)]
pub struct ThemeRegistry {
    pub selected: LookFeel,
}

impl ThemeRegistry {
    pub fn new(selected: LookFeel) -> Self { Self { selected } }
    pub fn current(&self) -> Theme { theme_for(self.selected) }
    pub fn switch(&mut self, feel: LookFeel) {
        self.selected = feel;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_are_user_selectable() {
        let mut r = ThemeRegistry::new(LookFeel::Windows);
        assert_eq!(r.current().name, "Windows");
        r.switch(LookFeel::Kde);
        assert_eq!(r.current().name, "KDE");
        assert_ne!(r.current().font, "Segoe UI");
    }
    #[test]
    fn themes_are_distinct() {
        assert_ne!(theme_for(LookFeel::Windows), theme_for(LookFeel::Kde));
    }
}

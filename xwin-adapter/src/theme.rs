//! Look-and-feel themes. X-window variants are many; the user is free.
//! The adapter never restricts the choice. Themes are registered by name
//! and selected by the user. Adding a variant is one registry entry.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub accent: String,
    pub corner_radius: u32,
    pub font: String,
    pub titlebar_height: u32,
}

/// Open registry: any X-window variant can be added. No fixed enum,
/// no allowlist, no restriction on the user's choice.
#[derive(Default)]
pub struct ThemeRegistry {
    themes: HashMap<String, Theme>,
    selected: Option<String>,
}

impl ThemeRegistry {
    pub fn new() -> Self {
        let mut r = Self::default();
        r.register(Theme {
            name: "Windows".into(),
            accent: "#0078D4".into(),
            corner_radius: 8,
            font: "Segoe UI".into(),
            titlebar_height: 32,
        });
        r.register(Theme {
            name: "KDE".into(),
            accent: "#38BDF8".into(),
            corner_radius: 0,
            font: "Noto Sans".into(),
            titlebar_height: 28,
        });
        r.selected = Some("Windows".into());
        r
    }

    pub fn register(&mut self, theme: Theme) {
        self.themes.insert(theme.name.clone(), theme);
    }

    /// Select any registered theme by name. Unknown names are rejected
    /// (but registration is always open, so the user can add it first).
    pub fn select(&mut self, name: &str) -> Result<(), String> {
        if self.themes.contains_key(name) {
            self.selected = Some(name.to_string());
            Ok(())
        } else {
            Err(format!("unknown theme: {name}"))
        }
    }

    pub fn current(&self) -> Option<&Theme> {
        self.selected.as_deref().and_then(|n| self.themes.get(n))
    }

    pub fn available(&self) -> Vec<String> {
        self.themes.keys().cloned().collect()
    }

    pub fn count(&self) -> usize {
        self.themes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn user_can_add_any_variant() {
        let mut r = ThemeRegistry::new();
        assert!(r.select("KDE").is_ok());
        r.register(Theme {
            name: "Xfce".into(),
            accent: "#000000".into(),
            corner_radius: 0,
            font: "Sans".into(),
            titlebar_height: 24,
        });
        assert!(r.select("Xfce").is_ok());
        assert_eq!(r.current().unwrap().name, "Xfce");
        assert_eq!(r.count(), 3);
    }
    #[test]
    fn unknown_rejected_but_registration_is_open() {
        let mut r = ThemeRegistry::new();
        assert!(r.select("NoSuchTheme").is_err());
        r.register(Theme {
            name: "NoSuchTheme".into(),
            accent: "#FFFFFF".into(),
            corner_radius: 4,
            font: "Any".into(),
            titlebar_height: 30,
        });
        assert!(r.select("NoSuchTheme").is_ok());
    }
}

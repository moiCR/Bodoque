use std::rc::Rc;

use gpui::{App, Global, Hsla, Pixels, SharedString, px};
use gpui_kit::component::{
    Theme, ThemeConfig, ThemeConfigColors, ThemeMode, try_parse_color,
};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer};

const UI_TOML: &str = include_str!("../../../utils/ui.toml");

fn de_f32_or_str<'de, D>(deserializer: D) -> Result<f32, D::Error>
where
    D: Deserializer<'de>,
{
    struct NumOrStrVisitor;

    impl<'de> Visitor<'de> for NumOrStrVisitor {
        type Value = f32;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a number or numeric string")
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<f32, E> {
            Ok(v as f32)
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<f32, E> {
            Ok(v as f32)
        }

        fn visit_f64<E: de::Error>(self, v: f64) -> Result<f32, E> {
            Ok(v as f32)
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<f32, E> {
            v.trim()
                .parse::<f32>()
                .map_err(|_| E::custom(format!("invalid numeric string: {v}")))
        }
    }

    deserializer.deserialize_any(NumOrStrVisitor)
}

fn de_opt_f32_or_str<'de, D>(deserializer: D) -> Result<Option<f32>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Inner {
        Num(f32),
        Int(i64),
        Str(String),
    }

    match Option::<Inner>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Inner::Num(v)) => Ok(Some(v)),
        Some(Inner::Int(v)) => Ok(Some(v as f32)),
        Some(Inner::Str(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                trimmed
                    .parse::<f32>()
                    .map(Some)
                    .map_err(|_| de::Error::custom(format!("invalid numeric string: {s}")))
            }
        }
    }
}

fn default_mode_string() -> String {
    "dark".to_string()
}

fn default_buttons_rounded() -> f32 {
    24.0
}

fn default_cards_rounded() -> f32 {
    16.0
}

fn default_inputs_rounded() -> f32 {
    24.0
}

fn default_font_family() -> Option<String> {
    Some("Geist".to_string())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    #[serde(default = "default_mode_string")]
    pub default_mode: String,
    #[serde(default = "default_font_family")]
    pub font_family: Option<String>,
    #[serde(default = "default_buttons_rounded", deserialize_with = "de_f32_or_str")]
    pub buttons_rounded: f32,
    #[serde(default = "default_cards_rounded", deserialize_with = "de_f32_or_str")]
    pub cards_rounded: f32,
    #[serde(default = "default_inputs_rounded", deserialize_with = "de_f32_or_str")]
    pub inputs_rounded: f32,
    #[serde(deserialize_with = "de_opt_f32_or_str")]
    pub radius: Option<f32>,
    #[serde(deserialize_with = "de_opt_f32_or_str")]
    pub radius_lg: Option<f32>,
    #[serde(deserialize_with = "de_opt_f32_or_str")]
    pub font_size: Option<f32>,
    pub shadow: Option<bool>,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            default_mode: default_mode_string(),
            font_family: default_font_family(),
            buttons_rounded: default_buttons_rounded(),
            cards_rounded: default_cards_rounded(),
            inputs_rounded: default_inputs_rounded(),
            radius: Some(16.0),
            radius_lg: Some(24.0),
            font_size: Some(14.0),
            shadow: Some(false),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ThemePalette {
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub surface: Option<String>,
    pub surface_foreground: Option<String>,
    pub surface_hover: Option<String>,
    pub input_background: Option<String>,
    pub primary: Option<String>,
    pub primary_border: Option<String>,
    pub primary_foreground: Option<String>,
    pub primary_hover: Option<String>,
    pub primary_active: Option<String>,
    pub secondary: Option<String>,
    pub secondary_foreground: Option<String>,
    pub secondary_hover: Option<String>,
    pub secondary_active: Option<String>,
    pub muted: Option<String>,
    pub muted_foreground: Option<String>,
    pub accent: Option<String>,
    pub accent_foreground: Option<String>,
    pub border: Option<String>,
    pub input: Option<String>,
    pub ring: Option<String>,
    pub danger: Option<String>,
    pub danger_foreground: Option<String>,
    pub success: Option<String>,
    pub success_foreground: Option<String>,
    pub warning: Option<String>,
    pub warning_foreground: Option<String>,
    pub info: Option<String>,
    pub info_foreground: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ThemePalettes {
    pub dark: ThemePalette,
    pub light: ThemePalette,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub general: GeneralConfig,
    pub theme: ThemePalettes,
}

impl Global for UiConfig {}

fn non_empty(opt: &Option<String>) -> Option<SharedString> {
    opt.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| SharedString::from(s.to_string()))
}

fn assign_if_some(target: &mut Option<SharedString>, val: &Option<String>) {
    if let Some(s) = non_empty(val) {
        *target = Some(s);
    }
}

impl UiConfig {
    pub fn load() -> Self {
        Self::from_toml(UI_TOML).expect("utils/ui.toml must be valid TOML")
    }

    pub fn from_toml(src: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(src)
    }

    pub fn default_mode(&self) -> ThemeMode {
        if self.general.default_mode.trim().eq_ignore_ascii_case("light") {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }

    pub fn buttons_rounded(&self) -> Pixels {
        px(self.general.buttons_rounded)
    }

    pub fn cards_rounded(&self) -> Pixels {
        px(self.general.cards_rounded)
    }

    pub fn inputs_rounded(&self) -> Pixels {
        px(self.general.inputs_rounded)
    }

    pub fn font_size(&self) -> Pixels {
        px(self.general.font_size.unwrap_or(14.0))
    }

    pub fn font_family(&self) -> SharedString {
        non_empty(&self.general.font_family).unwrap_or_else(|| SharedString::from("Geist"))
    }

    pub fn active_palette(&self, mode: ThemeMode) -> &ThemePalette {
        if mode.is_dark() {
            &self.theme.dark
        } else {
            &self.theme.light
        }
    }

    pub fn input_background(&self, mode: ThemeMode) -> Option<Hsla> {
        non_empty(&self.active_palette(mode).input_background)
            .and_then(|s| try_parse_color(&s).ok())
    }

    pub fn surface_hover(&self, mode: ThemeMode) -> Option<Hsla> {
        non_empty(&self.active_palette(mode).surface_hover)
            .and_then(|s| try_parse_color(&s).ok())
    }

    pub fn primary_border(&self, mode: ThemeMode) -> Option<Hsla> {
        non_empty(&self.active_palette(mode).primary_border)
            .and_then(|s| try_parse_color(&s).ok())
    }

    pub fn to_theme_config(&self, mode: ThemeMode) -> Rc<ThemeConfig> {
        let palette = self.active_palette(mode);

        let mut colors = ThemeConfigColors::default();
        assign_if_some(&mut colors.background, &palette.background);
        assign_if_some(&mut colors.foreground, &palette.foreground);

        assign_if_some(&mut colors.popover, &palette.surface);
        assign_if_some(&mut colors.sidebar, &palette.surface);
        assign_if_some(&mut colors.title_bar, &palette.surface);
        assign_if_some(&mut colors.list, &palette.surface);
        assign_if_some(&mut colors.table, &palette.surface);
        assign_if_some(&mut colors.popover_foreground, &palette.surface_foreground);
        assign_if_some(&mut colors.sidebar_foreground, &palette.surface_foreground);
        assign_if_some(&mut colors.list_hover, &palette.surface_hover);
        assign_if_some(&mut colors.table_hover, &palette.surface_hover);
        assign_if_some(&mut colors.button_hover, &palette.surface_hover);

        assign_if_some(&mut colors.primary, &palette.primary);
        assign_if_some(&mut colors.button_primary, &palette.primary);
        assign_if_some(&mut colors.primary_foreground, &palette.primary_foreground);
        assign_if_some(
            &mut colors.button_primary_foreground,
            &palette.primary_foreground,
        );
        assign_if_some(&mut colors.primary_hover, &palette.primary_hover);
        assign_if_some(&mut colors.button_primary_hover, &palette.primary_hover);
        assign_if_some(&mut colors.primary_active, &palette.primary_active);
        assign_if_some(&mut colors.button_primary_active, &palette.primary_active);

        assign_if_some(&mut colors.secondary, &palette.secondary);
        assign_if_some(&mut colors.button_secondary, &palette.secondary);
        assign_if_some(
            &mut colors.secondary_foreground,
            &palette.secondary_foreground,
        );
        assign_if_some(
            &mut colors.button_secondary_foreground,
            &palette.secondary_foreground,
        );
        assign_if_some(&mut colors.secondary_hover, &palette.secondary_hover);
        assign_if_some(&mut colors.button_secondary_hover, &palette.secondary_hover);
        assign_if_some(&mut colors.secondary_active, &palette.secondary_active);
        assign_if_some(
            &mut colors.button_secondary_active,
            &palette.secondary_active,
        );

        assign_if_some(&mut colors.muted, &palette.muted);
        assign_if_some(&mut colors.muted_foreground, &palette.muted_foreground);

        assign_if_some(&mut colors.accent, &palette.accent);
        assign_if_some(&mut colors.accent_foreground, &palette.accent_foreground);

        assign_if_some(&mut colors.border, &palette.border);
        assign_if_some(&mut colors.sidebar_border, &palette.border);
        assign_if_some(&mut colors.title_bar_border, &palette.border);
        assign_if_some(&mut colors.input, &palette.input);
        assign_if_some(&mut colors.ring, &palette.ring);

        assign_if_some(&mut colors.danger, &palette.danger);
        assign_if_some(&mut colors.button_danger, &palette.danger);
        assign_if_some(&mut colors.danger_foreground, &palette.danger_foreground);
        assign_if_some(
            &mut colors.button_danger_foreground,
            &palette.danger_foreground,
        );

        assign_if_some(&mut colors.success, &palette.success);
        assign_if_some(&mut colors.success_foreground, &palette.success_foreground);

        assign_if_some(&mut colors.warning, &palette.warning);
        assign_if_some(&mut colors.warning_foreground, &palette.warning_foreground);

        assign_if_some(&mut colors.info, &palette.info);
        assign_if_some(&mut colors.button_info, &palette.info);
        assign_if_some(&mut colors.info_foreground, &palette.info_foreground);
        assign_if_some(&mut colors.button_info_foreground, &palette.info_foreground);

        let mut cfg = ThemeConfig::default();
        cfg.name = SharedString::from(if mode.is_dark() {
            "Bodoque Dark"
        } else {
            "Bodoque Light"
        });
        cfg.mode = mode;
        cfg.font_family = non_empty(&self.general.font_family);
        cfg.font_size = self.general.font_size;
        cfg.radius = self
            .general
            .radius
            .map(|r| r.max(0.0).round() as usize);
        cfg.radius_lg = self
            .general
            .radius_lg
            .map(|r| r.max(0.0).round() as usize);
        cfg.shadow = self.general.shadow;
        cfg.colors = colors;

        Rc::new(cfg)
    }
}

pub fn init(cx: &mut App) {
    let config = UiConfig::load();
    let dark_cfg = config.to_theme_config(ThemeMode::Dark);
    let light_cfg = config.to_theme_config(ThemeMode::Light);
    let default_mode = config.default_mode();

    {
        let theme = Theme::global_mut(cx);
        if default_mode.is_dark() {
            theme.apply_config(&light_cfg);
            theme.apply_config(&dark_cfg);
        } else {
            theme.apply_config(&dark_cfg);
            theme.apply_config(&light_cfg);
        }
    }

    Theme::change(default_mode, None, cx);
    Theme::sync_scrollbar_appearance(cx);
    cx.set_global(config);
}

pub trait UiExt {
    fn ui(&self) -> &UiConfig;
    fn toggle_theme_mode(&mut self);
}

impl UiExt for App {
    fn ui(&self) -> &UiConfig {
        self.global::<UiConfig>()
    }

    fn toggle_theme_mode(&mut self) {
        let next_mode = if Theme::global(self).mode.is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        Theme::change(next_mode, None, self);
        Theme::sync_scrollbar_appearance(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_ui_toml() {
        let cfg = UiConfig::load();
        assert_eq!(cfg.font_family().as_ref(), "Geist");
        assert_eq!(cfg.general.buttons_rounded, 24.0);
        assert_eq!(cfg.buttons_rounded(), px(24.0));
        assert_eq!(cfg.inputs_rounded(), px(24.0));
        assert_eq!(cfg.cards_rounded(), px(16.0));
        assert_eq!(cfg.theme.dark.background.as_deref(), Some("#070708"));
        assert_eq!(cfg.theme.light.background.as_deref(), Some("#f0f4fa"));
        assert!(cfg.input_background(ThemeMode::Dark).is_some());
        assert!(cfg.primary_border(ThemeMode::Dark).is_some());
        assert!(cfg.surface_hover(ThemeMode::Light).is_some());
        assert_eq!(cfg.default_mode(), ThemeMode::Dark);
    }

    #[test]
    fn accepts_string_or_numeric_dimensions() {
        let from_str = UiConfig::from_toml(
            r#"
            [general]
            buttons_rounded = "24"
            cards_rounded = "16"
            font_size = "14"
            "#,
        )
        .unwrap();
        assert_eq!(from_str.general.buttons_rounded, 24.0);
        assert_eq!(from_str.general.cards_rounded, 16.0);
        assert_eq!(from_str.general.font_size, Some(14.0));

        let from_num = UiConfig::from_toml(
            r#"
            [general]
            buttons_rounded = 24
            cards_rounded = 16
            font_size = 14
            "#,
        )
        .unwrap();
        assert_eq!(from_num.general.buttons_rounded, 24.0);
        assert_eq!(from_num.general.cards_rounded, 16.0);
        assert_eq!(from_num.general.font_size, Some(14.0));
    }
}

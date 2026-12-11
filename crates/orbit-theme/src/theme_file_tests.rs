use super::{Theme, ThemeDocument, ThemeError, ThemeRegistry};

// Mixed hex/OKLCH sample from PRD §11.
const ORBIT_DARK: &str = r##"{
  "schema_version": 1,
  "name": "Orbit Dark",
  "appearance": "dark",
  "extends": "neutral-dark",
  "colors": {
    "background": "oklch(0.191 0.004 60)",
    "foreground": "#EDEDED",
    "surface": "oklch(0.222 0.006 60)",
    "border": "oklch(0.321 0.008 60)",
    "accent": "#E2795B"
  },
  "typography": { "font_family": "Inter", "font_size": 13 },
  "radius": { "sm": 4, "md": 6, "lg": 8 },
  "density": "default",
  "motion": { "enabled": true, "fast_ms": 100, "normal_ms": 160, "slow_ms": 240 }
}"##;

#[test]
fn prd_theme_round_trips_to_stable_hex() -> Result<(), ThemeError> {
    let document = ThemeDocument::from_json(ORBIT_DARK)?;
    let mut registry = ThemeRegistry::new();
    registry.register(&document)?;
    let resolved = registry.get("Orbit Dark").expect("registered theme");
    assert_eq!(resolved.muted_foreground, Theme::dark().muted_foreground);
    assert_ne!(resolved.border, Theme::dark().border);

    let exported = document.to_json()?;
    assert!(!exported.contains("oklch("));
    assert!(exported.contains("#E2795B"));
    assert!(exported.contains("Inter"));
    assert!(exported.contains("240"));
    let reloaded = ThemeDocument::from_json(&exported)?;
    assert_eq!(exported, reloaded.to_json()?);
    ThemeRegistry::new().register(&reloaded)?;
    Ok(())
}

#[test]
fn built_in_orbit_dark_matches_the_prd_palette_and_can_be_inherited() -> Result<(), ThemeError> {
    let mut registry = ThemeRegistry::new();
    let reference = registry
        .register(&ThemeDocument::from_json(ORBIT_DARK)?)?
        .clone();
    let built_in = registry.get("orbit-dark").expect("Orbit Dark built-in");
    assert_eq!(built_in.background, reference.background);
    assert_eq!(built_in.surface, reference.surface);
    assert_eq!(built_in.foreground, reference.foreground);
    assert_eq!(built_in.border, reference.border);
    assert_eq!(built_in.accent.background, reference.accent.background);
    assert_eq!(built_in.accent.hover, reference.accent.hover);
    assert_eq!(built_in.focus, reference.focus);
    assert_ne!(built_in.surface, Theme::dark().surface);

    let child =
        ThemeDocument::from_json(r#"{"schema_version":1,"name":"Custom","extends":"orbit-dark"}"#)?;
    assert_eq!(registry.register(&child)?.surface, reference.surface);
    Ok(())
}

#[test]
fn custom_themes_inherit_and_override_only_supplied_colors() -> Result<(), ThemeError> {
    let mut registry = ThemeRegistry::new();
    registry.register(&ThemeDocument::from_json(ORBIT_DARK)?)?;
    let child = ThemeDocument::from_json(
        r##"{
        "schema_version": 1, "name": "Teal", "extends": "Orbit Dark",
        "colors": {"accent": "oklch(0.75 0.2 185)"}
    }"##,
    )?;
    registry.register(&child)?;
    let resolved = registry.get("Teal").expect("registered child");
    let parent = registry.get("Orbit Dark").expect("registered parent");
    assert_eq!(resolved.background, parent.background);
    assert_eq!(resolved.foreground, parent.foreground);
    assert_ne!(resolved.accent.background, parent.accent.background);
    assert_ne!(resolved.accent.background, resolved.accent.hover);
    Ok(())
}

#[test]
fn schema_and_color_errors_are_typed() {
    assert!(matches!(
        ThemeDocument::from_json(r#"{"schema_version":2,"name":"Future"}"#),
        Err(ThemeError::SchemaVersion(2))
    ));
    for token in [
        "#GGGGGG",
        "#ffffffff00",
        "oklch(0.5 xyz 20)",
        "oklch(0.5 0.1 20 / 50%)",
    ] {
        let json =
            format!(r#"{{"schema_version":1,"name":"Broken","colors":{{"accent":"{token}"}}}}"#);
        assert!(
            matches!(
                ThemeDocument::from_json(&json),
                Err(ThemeError::InvalidColor {
                    token: "accent",
                    ..
                })
            ),
            "{token}"
        );
    }
}

#[test]
fn failed_registration_does_not_install_a_theme() -> Result<(), ThemeError> {
    let mut registry = ThemeRegistry::new();
    for json in [
        r#"{"schema_version":1,"name":"Broken","extends":"missing"}"#,
        r#"{"schema_version":1,"name":"Broken","extends":"Broken"}"#,
    ] {
        let document = ThemeDocument::from_json(json)?;
        assert!(matches!(
            registry.register(&document),
            Err(ThemeError::UnknownBase(_))
        ));
        assert!(registry.get("Broken").is_none());
    }
    let low_contrast = ThemeDocument::from_json(
        r##"{
        "schema_version":1,"name":"Broken","colors":{"foreground":"#FFFFFF"}
    }"##,
    )?;
    assert!(matches!(
        registry.register(&low_contrast),
        Err(ThemeError::TextContrast(_))
    ));
    assert!(registry.get("Broken").is_none());
    let duplicate = ThemeDocument::from_json(r#"{"schema_version":1,"name":"neutral-light"}"#)?;
    assert!(matches!(
        registry.register(&duplicate),
        Err(ThemeError::DuplicateName(_))
    ));
    Ok(())
}

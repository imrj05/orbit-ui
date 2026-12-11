use std::collections::HashSet;

use super::*;

const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 8h12" stroke="black"/></svg>"#;

#[test]
fn bundled_icons_have_unique_listed_and_loadable_paths() -> gpui::Result<()> {
    let assets = IconAssets::default();
    let paths = assets.list("orbit/icons/builtin/")?;
    assert_eq!(paths.len(), 20);
    let unique: HashSet<_> = paths.iter().map(SharedString::as_ref).collect();
    assert_eq!(unique.len(), paths.len());
    assert_eq!(paths, assets.list("orbit/icons")?);
    for &name in IconName::ALL {
        assert!(unique.contains(name.path()), "{}", name.path());
        let bytes = assets.load(name.path())?.expect("bundled bytes");
        assert!(!bytes.is_empty(), "{}", name.path());
    }
    assert_eq!(
        IconName::MoreHorizontal.path(),
        "orbit/icons/builtin/more-horizontal.svg"
    );
    assert!(assets.load("orbit/icons/builtin/missing.svg")?.is_none());
    Ok(())
}

#[test]
fn registered_icons_use_canonical_paths_and_list_by_pack() -> gpui::Result<()> {
    let mut assets = IconAssets::default();
    assets.register_icon_pack("product-ui", [("plus", SVG)])?;
    assets.register_icon_pack("product-ui-2", [("plus", SVG)])?;
    let path = "orbit/icons/product-ui/plus.svg";
    assert_eq!(assets.load(path)?.as_deref(), Some(SVG));
    assert_eq!(
        assets.list("orbit/icons/product-ui")?,
        [SharedString::from(path)]
    );
    assert_eq!(assets.list("orbit/icons")?.len(), IconName::ALL.len() + 2);
    for invalid in [
        "orbit/icons/product-ui/plus",
        "orbit/icons/product-ui//plus.svg",
        "orbit/icons/product-ui/../plus.svg",
        "orbit/icons/product-ui/plus.svg.svg",
    ] {
        assert!(assets.load(invalid)?.is_none(), "{invalid}");
    }
    Ok(())
}

#[test]
fn pack_registration_rejects_invalid_keys_and_is_atomic() -> gpui::Result<()> {
    let mut assets = IconAssets::default();
    for key in [
        "",
        "Product",
        "../product",
        "one/two",
        "one\\two",
        "a.svg",
        "bad--key",
        "-bad",
    ] {
        assert_eq!(
            assets.register_icon_pack(key, [("valid", SVG)]),
            Err(IconPackError::InvalidPackKey(key.into())),
        );
        assert_eq!(
            assets.register_icon_pack("product", [("valid", SVG), (key, SVG)]),
            Err(IconPackError::InvalidIconKey(key.into())),
        );
    }
    assert!(assets.list("orbit/icons/product")?.is_empty());
    assert_eq!(
        assets.register_icon_pack("product", [("valid", SVG), ("valid", SVG)]),
        Err(IconPackError::DuplicateIcon("valid".into())),
    );
    assets.register_icon_pack("product", [("valid", SVG)])?;
    assert_eq!(
        assets.register_icon_pack("product", [("other", SVG)]),
        Err(IconPackError::DuplicatePack("product".into())),
    );
    assert_eq!(
        assets.register_icon_pack("builtin", [("plus", SVG)]),
        Err(IconPackError::DuplicatePack("builtin".into())),
    );
    assert_eq!(
        assets.load("orbit/icons/product/valid.svg")?.as_deref(),
        Some(SVG)
    );
    assert!(assets.load("orbit/icons/product/other.svg")?.is_none());
    Ok(())
}

struct HostAssets;

impl AssetSource for HostAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == "host/error" {
            return Err(std::io::Error::other("host error").into());
        }
        Ok(matches!(
            path,
            "host/logo.svg" | "orbit/icons/host/logo.svg" | "orbit/icons/builtin/plus.svg"
        )
        .then_some(Cow::Borrowed(SVG)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(match path {
            "host" => vec!["host/logo.svg".into()],
            "orbit/icons/host" => vec!["orbit/icons/host/logo.svg".into()],
            _ => Vec::new(),
        })
    }
}

#[test]
fn only_paths_outside_the_reserved_namespace_delegate_to_host() -> gpui::Result<()> {
    let assets = IconAssets::new(HostAssets);
    assert_eq!(assets.load("host/logo.svg")?.as_deref(), Some(SVG));
    assert!(assets.load("host/missing.svg")?.is_none());
    assert!(assets.load("host/error").is_err());
    assert_eq!(assets.list("host")?, [SharedString::from("host/logo.svg")]);
    assert!(assets.load("orbit/icons/host/logo.svg")?.is_none());
    assert!(assets.list("orbit/icons/host")?.is_empty());
    assert_eq!(
        assets.load(IconName::Plus.path())?.as_deref(),
        Some(IconName::Plus.bytes())
    );
    Ok(())
}

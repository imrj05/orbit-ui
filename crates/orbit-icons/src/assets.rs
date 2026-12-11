use std::{borrow::Cow, collections::BTreeMap, error::Error, fmt};

use gpui::{AssetSource, SharedString};

use crate::IconName;

const ICON_ROOT: &str = "orbit/icons";
const ICON_PREFIX: &str = "orbit/icons/";
const BUILTIN_PACK: &str = "builtin";

type Pack = BTreeMap<String, Cow<'static, [u8]>>;

/// The GPUI asset source for bundled and registered Orbit icons.
///
/// The `orbit/icons` namespace belongs to Orbit, including unregistered paths.
/// Requests outside it are delegated to the host asset source, if provided.
pub struct IconAssets {
    host: Box<dyn AssetSource>,
    packs: BTreeMap<String, Pack>,
}

impl Default for IconAssets {
    fn default() -> Self {
        Self::new(())
    }
}

impl IconAssets {
    /// Creates an icon source that delegates other asset requests to `host`.
    pub fn new(host: impl AssetSource) -> Self {
        Self {
            host: Box::new(host),
            packs: BTreeMap::new(),
        }
    }

    /// Registers a pack before installation with `Application::with_assets`.
    ///
    /// Each item is an icon name without `.svg` and its SVG bytes. Names and
    /// pack keys use lowercase ASCII letters or digits, optionally separated
    /// by single hyphens. The `builtin` pack key is reserved. A registered icon
    /// can be used with `Icon::custom("orbit/icons/<pack>/<name>.svg")`.
    ///
    /// On error, no entries from this pack are registered. GPUI parses the
    /// SVG bytes at render time, not during registration.
    pub fn register_icon_pack<K, B>(
        &mut self,
        pack: &str,
        icons: impl IntoIterator<Item = (K, B)>,
    ) -> Result<(), IconPackError>
    where
        K: AsRef<str>,
        B: Into<Cow<'static, [u8]>>,
    {
        if !valid_key(pack) {
            return Err(IconPackError::InvalidPackKey(pack.into()));
        }
        if pack == BUILTIN_PACK || self.packs.contains_key(pack) {
            return Err(IconPackError::DuplicatePack(pack.into()));
        }

        let mut entries = BTreeMap::new();
        for (name, bytes) in icons {
            let name = name.as_ref();
            if !valid_key(name) {
                return Err(IconPackError::InvalidIconKey(name.into()));
            }
            if entries.insert(name.into(), bytes.into()).is_some() {
                return Err(IconPackError::DuplicateIcon(name.into()));
            }
        }
        self.packs.insert(pack.into(), entries);
        Ok(())
    }
}

impl AssetSource for IconAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == ICON_ROOT {
            return Ok(None);
        }
        let Some(relative_path) = path.strip_prefix(ICON_PREFIX) else {
            return self.host.load(path);
        };
        let Some((pack, filename)) = relative_path.split_once('/') else {
            return Ok(None);
        };
        if pack == BUILTIN_PACK {
            return Ok(IconName::ALL
                .iter()
                .find(|icon| icon.path() == path)
                .map(|icon| Cow::Borrowed(icon.bytes())));
        }
        Ok(filename
            .strip_suffix(".svg")
            .and_then(|name| self.packs.get(pack)?.get(name))
            .cloned())
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        if path != ICON_ROOT && !path.starts_with(ICON_PREFIX) {
            return self.host.list(path);
        }

        // Return canonical paths, treating a query as a directory or exact key.
        let path = path.trim_end_matches('/');
        let matches = |key: &str| {
            key == path
                || key
                    .strip_prefix(path)
                    .is_some_and(|rest| rest.starts_with('/'))
        };
        Ok(IconName::ALL
            .iter()
            .map(|icon| icon.path().into())
            .chain(self.packs.iter().flat_map(|(pack, icons)| {
                icons
                    .keys()
                    .map(move |name| SharedString::from(format!("{ICON_PREFIX}{pack}/{name}.svg")))
            }))
            .filter(|key| matches(key))
            .collect())
    }
}

fn valid_key(key: &str) -> bool {
    key.split('-').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// An invalid or conflicting key in an icon pack registration.
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum IconPackError {
    /// The pack key is not lowercase kebab-case.
    InvalidPackKey(String),
    /// An icon key is not lowercase kebab-case.
    InvalidIconKey(String),
    /// The pack key is already registered or reserved.
    DuplicatePack(String),
    /// The same icon key appears twice in this pack.
    DuplicateIcon(String),
}

impl fmt::Display for IconPackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPackKey(key) => write!(f, "invalid icon pack key {key:?}"),
            Self::InvalidIconKey(key) => write!(f, "invalid icon key {key:?}"),
            Self::DuplicatePack(key) => write!(f, "icon pack {key:?} is already in use"),
            Self::DuplicateIcon(key) => write!(f, "repeated icon key {key:?} in pack"),
        }
    }
}

impl Error for IconPackError {}

#[cfg(test)]
mod tests;

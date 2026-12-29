use hotkey_editor_application::slot::IconPath;
use std::fmt;

const REPLACEABLE_TEXTURES_PREFIX: &str = "replaceabletextures/";

#[derive(Clone, PartialEq, Debug)]
pub struct IconAddress {
    address: String,
}

fn resolve_base() -> String {
    dioxus_cli_config::base_path().unwrap_or_default()
}

impl IconAddress {
    fn compose_address_prefix(base: &str) -> String {
        let base_path = base.trim_matches('/');
        if base_path.is_empty() {
            String::from("/icons/")
        } else {
            format!("/{base_path}/icons/")
        }
    }

    pub fn parse_database_path(database_icon_path: &str) -> Self {
        let lowercase_path = database_icon_path.to_ascii_lowercase();
        let image_path = match lowercase_path.strip_suffix(".blp") {
            Some(stem) => format!("{stem}.png"),
            None => lowercase_path,
        };
        let prefix = Self::compose_address_prefix(&resolve_base());
        let address = format!("{prefix}{image_path}");
        Self { address }
    }

    pub fn parse_binding_path(raw_binding_icon: &str) -> Self {
        let unified_separators = raw_binding_icon.replace('\\', "/").to_ascii_lowercase();
        let trimmed_prefix = unified_separators
            .strip_prefix(REPLACEABLE_TEXTURES_PREFIX)
            .unwrap_or(&unified_separators);
        let image_path = match trimmed_prefix.strip_suffix(".blp") {
            Some(stem) => format!("{stem}.png"),
            None => trimmed_prefix.to_string(),
        };
        let prefix = Self::compose_address_prefix(&resolve_base());
        let address = format!("{prefix}{image_path}");
        Self { address }
    }

    pub fn parse_icon_path(icon_path: &IconPath) -> Self {
        match icon_path {
            IconPath::CatalogIcon { path } => Self::parse_database_path(path),
            IconPath::FileIcon { path } => Self::parse_binding_path(path),
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}

impl fmt::Display for IconAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn an_address_starts_with_the_base_of_the_page() {
        let bases = ["", "/", "/warcraft-hotkey-editor/"];

        let prefixes = bases.map(IconAddress::compose_address_prefix);

        assert_eq!(
            prefixes,
            ["/icons/", "/icons/", "/warcraft-hotkey-editor/icons/"]
        );
    }

    #[wasm_bindgen_test]
    fn an_icon_of_a_file_has_the_address_of_its_picture() {
        let paths = [
            r"ReplaceableTextures\CommandButtons\BTNHeal.blp",
            r"Units\Heal.tga",
        ];

        let icons = paths.map(|path| IconPath::FileIcon {
            path: String::from(path),
        });

        let addresses = icons.map(|icon| IconAddress::parse_icon_path(&icon).address().to_owned());
        assert!(addresses[0].ends_with("btnheal.png"));
        assert!(addresses[1].ends_with("heal.tga"));
    }

    #[wasm_bindgen_test]
    fn an_icon_of_the_catalog_has_the_address_of_its_picture() {
        let paths = ["btnheal.dds", "btnheal"];

        let icons = paths.map(|path| IconPath::CatalogIcon {
            path: String::from(path),
        });

        let addresses = icons.map(|icon| IconAddress::parse_icon_path(&icon).address().to_owned());
        assert!(addresses.iter().all(|address| address.contains("btnheal")));
    }
}

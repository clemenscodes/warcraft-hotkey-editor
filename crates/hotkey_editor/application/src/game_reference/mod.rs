use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_command_card::{CatalogGrids, UnitGrids};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_modification::normal_form::{KeysImport, NormalForm};
use std::sync::Arc;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameReference {
    catalog: Catalog,
    catalog_grids: CatalogGrids,
    normal_form: Arc<NormalForm>,
}

impl Layer for GameReference {
    type Layer = ApplicationLayer;
}

impl From<(Catalog, &str)> for GameReference {
    fn from((catalog, default_text): (Catalog, &str)) -> Self {
        let catalog_grids = CatalogGrids::from(&catalog);
        let default_keys = CustomKeys::from((&catalog, default_text));
        let normal_form = NormalForm::from((&catalog, &catalog_grids, default_keys));
        Self {
            catalog,
            catalog_grids,
            normal_form: Arc::new(normal_form),
        }
    }
}

impl GameReference {
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn catalog_grids(&self) -> &CatalogGrids {
        &self.catalog_grids
    }

    pub fn resolve_unit_grids(&self, unit: ObjectIdentity) -> UnitGrids {
        let unit_grids = self.catalog_grids.maybe_unit(unit);
        unit_grids.cloned().unwrap_or_else(|| UnitGrids::from(unit))
    }

    pub fn parse_keys(&self, text: &str) -> CustomKeys {
        let custom_keys = CustomKeys::from((&self.catalog, text));
        self.normalize_keys(custom_keys)
    }

    pub fn normalize_keys(&self, custom_keys: CustomKeys) -> CustomKeys {
        self.normal_form.normalize_keys(&self.catalog, custom_keys)
    }

    pub fn import_text(&self, text: &str) -> KeysImport {
        self.normal_form.import_text(&self.catalog, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_unit_the_catalog_lacks_has_no_grids() {
        let game_reference = GameReference::from((catalog_factory(), ""));
        let unit = ObjectIdentity::new("zzzz");

        let unit_grids = game_reference.resolve_unit_grids(unit);

        assert_eq!(unit_grids, UnitGrids::from(unit));
    }

    #[test]
    fn a_parse_is_in_its_normal_form() {
        let game_reference = GameReference::from((catalog_factory(), ""));

        let custom_keys = game_reference.parse_keys("");

        assert_eq!(
            game_reference.normalize_keys(custom_keys.clone()),
            custom_keys
        );
    }

    #[test]
    fn an_empty_import_yields_the_default_keys() {
        let game_reference = GameReference::from((catalog_factory(), ""));

        let import = game_reference.import_text("");

        assert_eq!(import.custom_keys(), &game_reference.parse_keys(""));
    }
}

use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_conflict::plan::CascadePlan;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_modification::resolution::ConflictResolution;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolutionPreviewQuery;

impl Layer for ResolutionPreviewQuery {
    type Layer = ApplicationLayer;
}

impl Query for ResolutionPreviewQuery {
    type Output = CascadePlan;
}

impl ResolutionPreviewQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: Option<&CustomKeys>,
    ) -> CascadePlan {
        let default_keys = CustomKeys::default();
        let custom_keys = custom_keys.unwrap_or(&default_keys).clone();
        let catalog = game_reference.catalog();
        let catalog_grids = game_reference.catalog_grids();
        let resolution = ConflictResolution::from((catalog, catalog_grids, custom_keys));
        resolution.plan().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_document_previews_an_empty_plan() {
        let game_reference = GameReference::default();
        let answer = ResolutionPreviewQuery.answer(&game_reference, None);
        assert!(answer.moves().is_empty());
    }
}

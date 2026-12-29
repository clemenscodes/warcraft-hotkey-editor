use dioxus::prelude::{ReadableExt, use_context, use_context_provider, use_memo};
use hotkey_editor_application::unit::UnitVisibility;

use crate::services::editor::model::use_editor_model;
use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use crate::services::unit_catalog::UnitCatalogService;
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::unit::UnitRosterQuery;
use hotkey_editor_application::unit::UnitFilter;

pub(crate) fn use_unit_catalog() -> UnitCatalogService {
    use_context()
}

pub(crate) fn use_unit_catalog_provider() -> UnitCatalogService {
    let editor_model = use_editor_model();
    let navigation = use_view_navigation();
    let editor = use_editor_state();
    let active_race = navigation.active_race();
    let unit_modes = navigation.unit_modes();
    let search_query = navigation.search_query();
    let search_field = editor.search_field();
    let abilityless_unit_visibility = editor.abilityless_unit_visibility();
    let variant_expansion = editor.variant_expansion();
    let search_race_scope = editor.search_race_scope();
    let filter = use_memo(move || UnitFilter {
        race: *active_race.read(),
        modes: *unit_modes.read(),
        visibility: UnitVisibility {
            has_placeholders: *abilityless_unit_visibility.read(),
            has_variants: *variant_expansion.read(),
        },
        search_text: search_query.read().clone(),
        search_field: *search_field.read(),
        search_races: search_race_scope.read().clone(),
    });
    let listing = use_memo(move || {
        let game_guide = editor_model.read().game_guide();
        game_guide.resolve_query(filter.read().clone())
    });
    let roster = use_memo(move || {
        let visibility = UnitVisibility {
            has_placeholders: *abilityless_unit_visibility.read(),
            has_variants: *variant_expansion.read(),
        };
        let game_guide = editor_model.read().game_guide();
        game_guide.resolve_query(UnitRosterQuery { visibility })
    });
    let service = UnitCatalogService::from((filter, listing, roster));
    use_context_provider(|| service);
    service
}

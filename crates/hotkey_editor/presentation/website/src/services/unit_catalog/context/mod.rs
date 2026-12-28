use dioxus::prelude::{ReadableExt, use_context, use_context_provider, use_memo};
use warcraft_application::unit::filter::visibility::UnitVisibility;

use crate::services::editor_state::context::use_editor_state;
use crate::services::game_reference::use_game_reference;
use crate::services::navigation::context::use_view_navigation;
use crate::services::unit_catalog::UnitCatalogService;
use warcraft_application::unit::filter::visibility::{PlaceholderVisibility, VariantVisibility};
use warcraft_application::unit::filter::{UnitFilter, UnitFilterBlueprint};
use warcraft_application::unit::listing::UnitListing;
use warcraft_application::unit::roster::{UnitRoster, UnitRosterQuery};

pub(crate) fn use_unit_catalog() -> UnitCatalogService {
    use_context()
}

pub(crate) fn use_unit_catalog_provider() -> UnitCatalogService {
    let game_reference = use_game_reference();
    let navigation = use_view_navigation();
    let editor = use_editor_state();
    let active_race = navigation.active_race();
    let unit_modes = navigation.unit_modes();
    let search_query = navigation.search_query();
    let search_field = editor.search_field();
    let abilityless_unit_visibility = editor.abilityless_unit_visibility();
    let variant_expansion = editor.variant_expansion();
    let search_race_scope = editor.search_race_scope();
    let filter = use_memo(move || {
        let race = *active_race.read();
        let modes = *unit_modes.read();
        let query = search_query.read().clone();
        let field = *search_field.read();
        let visibility = UnitVisibility::from((
            PlaceholderVisibility::from(*abilityless_unit_visibility.read()),
            VariantVisibility::from(*variant_expansion.read()),
        ));
        let scope = search_race_scope.read().clone();
        UnitFilterBlueprint {
            visibility,
            search_text: query,
            search_field: field,
            search_races: scope,
            ..UnitFilterBlueprint::from((race, modes))
        }
    });
    let listing = use_memo(move || {
        let current_filter = UnitFilter::from(filter.read().clone());
        UnitListing::from((game_reference.read().catalog(), &current_filter))
    });
    let roster = use_memo(move || {
        let visibility = UnitVisibility::from((
            PlaceholderVisibility::from(*abilityless_unit_visibility.read()),
            VariantVisibility::from(*variant_expansion.read()),
        ));
        let query = UnitRosterQuery::from(visibility);
        UnitRoster::from((game_reference.read().catalog(), query))
    });
    let service = UnitCatalogService::from((filter, listing, roster));
    use_context_provider(|| service);
    service
}

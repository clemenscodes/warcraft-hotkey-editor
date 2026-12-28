pub mod components;
mod model;
mod style;
mod view;

pub use view::SearchDialogFiltersView;

use components::companion_group::CompanionGroup;
use components::mode_group::ModeGroup;
use components::races_group::RacesGroup;
use components::unit_group_search::UnitGroupSearch;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SearchDialogFiltersModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchDialogFilters(props: SearchDialogFiltersView) -> Element {
    let model = SearchDialogFiltersModel::from(&props);
    let departure_state = model.departure_state;
    rsx! {
        div {
            class: CLASS,
            aria_hidden: departure_state,
            UnitGroupSearch {}
            ModeGroup {}
            CompanionGroup {}
            RacesGroup {}
        }
    }
}

assert_component!(SearchDialogFilters);

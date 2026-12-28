pub mod components;
mod model;
mod view;

pub use view::ChevronIconView;

use components::closed_race_scope_chevron::ClosedRaceScopeChevron;
use components::open_race_scope_chevron::OpenRaceScopeChevron;
use dioxus::prelude::{Element, component, rsx};
use model::ChevronIconModel;
use tw_macro::assert_component;

#[component]
pub fn ChevronIcon(props: ChevronIconView) -> Element {
    let model = ChevronIconModel::from(&props);
    match model.open_state {
        true => rsx! {
            OpenRaceScopeChevron {}
        },
        false => rsx! {
            ClosedRaceScopeChevron {}
        },
    }
}

assert_component!(ChevronIcon);

pub mod components;
mod model;
mod view;

pub use view::AbilityIconHostView;
mod style;

use components::ability_icon::AbilityIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AbilityIconHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AbilityIconHost(props: AbilityIconHostView) -> Element {
    let model = AbilityIconHostModel::from(&props);
    let name = model.name;
    let icon_address = model.icon_address;
    let carrier_count = model.carrier_count;
    let winner_state = model.winner_state;
    let lock_state = model.lock_state;
    let inspection = model.inspection;
    rsx! {
        div {
            class: CLASS,
            AbilityIcon {
                name,
                icon_address,
                carrier_count,
                winner_state,
                lock_state,
                inspection,
            }
        }
    }
}

assert_component!(AbilityIconHost);

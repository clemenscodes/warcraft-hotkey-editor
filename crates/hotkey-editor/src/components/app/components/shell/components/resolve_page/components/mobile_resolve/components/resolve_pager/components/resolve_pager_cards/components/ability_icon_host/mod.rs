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
pub fn AbilityIconHost(props: AbilityIconHostModel) -> Element {
    let name = props.name;
    let icon_url = props.icon_url;
    let carrier_count = props.carrier_count;
    let is_winner = props.is_winner;
    let lock_state = props.lock_state;
    let inspection = props.inspection;
    rsx! {
        div {
            class: CLASS,
            AbilityIcon {
                name,
                icon_url,
                carrier_count,
                is_winner,
                lock_state,
                inspection,
            }
        }
    }
}

assert_component!(AbilityIconHost);

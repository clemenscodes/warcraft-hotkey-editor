mod model;
mod style;

use crate::components::app::components::shell::components::race_tab_banner::components::race_tab_state::RaceTabState;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NeutralRaceTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NeutralRaceTab(props: NeutralRaceTabModel) -> Element {
    let is_active = props.is_active;
    let label = props.label;
    let onclick = props.onclick;
    let onkeydown = props.onkeydown;
    rsx! {
        div {
            class: CLASS,
            RaceTabState {
                is_active,
                label,
                onclick,
                onkeydown,
            }
        }
    }
}

assert_component!(NeutralRaceTab);

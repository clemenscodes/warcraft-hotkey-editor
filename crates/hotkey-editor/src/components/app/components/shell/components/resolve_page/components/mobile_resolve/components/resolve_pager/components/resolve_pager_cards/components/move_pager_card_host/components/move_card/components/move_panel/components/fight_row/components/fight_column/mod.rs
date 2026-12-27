pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FightColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_pager::components::resolve_pager_cards::components::ability_icon_host::AbilityIconHost;
use components::fight_name_button::FightNameButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{FightColumnPresentation, use_fight_column};
use model::FightColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightColumn(props: FightColumnModel) -> Element {
    let FightColumnPresentation {
        name,
        object_id,
        has_unit,
        onclick,
        icon_url,
        carrier_count,
        lock_state,
        inspection,
    } = use_fight_column(&props);
    let button_name = name.clone();
    rsx! {
        div {
            class: CLASS,
            FightNameButton {
                name: button_name,
                object_id,
                has_unit,
                onclick,
            }
            AbilityIconHost {
                name,
                icon_url,
                carrier_count,
                is_winner: false,
                lock_state,
                inspection,
            }
        }
    }
}

assert_component!(FightColumn);

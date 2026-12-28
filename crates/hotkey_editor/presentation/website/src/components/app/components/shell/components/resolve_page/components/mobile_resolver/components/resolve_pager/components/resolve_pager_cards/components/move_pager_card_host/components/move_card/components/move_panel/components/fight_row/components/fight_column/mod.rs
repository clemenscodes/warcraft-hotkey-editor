pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FightColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::ability_icon_host::AbilityIconHost;
use components::fight_name_button::FightNameButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{FightColumnPresentation, use_fight_column};
use model::FightColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightColumn(props: FightColumnView) -> Element {
    let model = FightColumnModel::from(&props);
    let FightColumnPresentation {
        name,
        object_identity,
        has_unit,
        click_handler,
        icon_address,
        carrier_count,
        lock_state,
        inspection,
    } = use_fight_column(&model);
    let button_name = name.clone();
    rsx! {
        div {
            class: CLASS,
            FightNameButton {
                name: button_name,
                object_identity,
                has_unit,
                click_handler,
            }
            AbilityIconHost {
                name,
                icon_address,
                carrier_count,
                winner_state: false,
                lock_state,
                inspection,
            }
        }
    }
}

assert_component!(FightColumn);

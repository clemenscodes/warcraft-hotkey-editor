mod model;
mod presentation;
mod view;

pub use view::FightColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::ability_icon_host::AbilityIconHost;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::fight_name_plate::FightNamePlate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::FightColumnPresentation;
use model::FightColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightColumn(props: FightColumnView) -> Element {
    let model = FightColumnModel::from(&props);
    let unresolved_view = model.unresolved_view;
    let model = FightColumnPresentation::from(&unresolved_view);
    let FightColumnPresentation {
        name,
        object_identity,
        icon_address,
        carrier_count,
        lock_state,
        inspection,
    } = model;
    let plate_name = name.clone();
    rsx! {
        div {
            class: CLASS,
            FightNamePlate {
                name: plate_name,
                object_identity,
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

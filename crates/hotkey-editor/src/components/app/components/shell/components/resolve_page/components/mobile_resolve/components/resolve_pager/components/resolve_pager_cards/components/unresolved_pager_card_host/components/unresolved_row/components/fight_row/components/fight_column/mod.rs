mod model;
mod presentation;
mod view;

pub use view::FightColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_pager::components::resolve_pager_cards::components::ability_icon_host::AbilityIconHost;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_pager::components::resolve_pager_cards::components::fight_name_plate::FightNamePlate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::FightColumnPresentation;
use model::FightColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightColumn(props: FightColumnModel) -> Element {
    let unresolved_view = props.unresolved_view;
    let model = FightColumnPresentation::from(&unresolved_view);
    let FightColumnPresentation {
        name,
        object_id,
        icon_url,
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
                object_id,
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

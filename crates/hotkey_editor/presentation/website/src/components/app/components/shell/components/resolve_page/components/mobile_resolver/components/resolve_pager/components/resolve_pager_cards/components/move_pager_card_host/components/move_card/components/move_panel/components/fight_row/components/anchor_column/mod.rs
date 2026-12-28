mod model;
mod presentation;
mod view;

pub use view::AnchorColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::ability_icon_host::AbilityIconHost;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::fight_name_plate::FightNamePlate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::AnchorColumnPresentation;
use model::AnchorColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AnchorColumn(props: AnchorColumnView) -> Element {
    let model = AnchorColumnModel::from(&props);
    let move_view = model.move_view;
    let Some(model) = AnchorColumnPresentation::resolve_move_anchor(&move_view) else {
        return rsx! {};
    };
    let AnchorColumnPresentation {
        name,
        object_identity,
        icon_address,
        carrier_count,
        winner_state,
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
                winner_state,
                lock_state,
                inspection,
            }
        }
    }
}

assert_component!(AnchorColumn);

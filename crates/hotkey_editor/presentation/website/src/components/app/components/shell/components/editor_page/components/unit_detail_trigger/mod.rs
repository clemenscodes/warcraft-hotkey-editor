pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitDetailTriggerView;
mod style;

use components::detail_dialog::DetailDialog;
use components::unit_detail_button::UnitDetailButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailTriggerModel;
use presentation::{UnitDetailTriggerPresentation, use_unit_detail_trigger};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailTrigger(props: UnitDetailTriggerView) -> Element {
    let model = UnitDetailTriggerModel::from(&props);
    let UnitDetailTriggerPresentation {
        icon_address,
        unit_identity,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    } = use_unit_detail_trigger(&model);
    rsx! {
        div {
            class: CLASS,
            onpointerdown: pointer_down_handler,
            UnitDetailButton {
                source: icon_address,
                click_handler,
            }
            DetailDialog {
                unit_identity,
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(UnitDetailTrigger);

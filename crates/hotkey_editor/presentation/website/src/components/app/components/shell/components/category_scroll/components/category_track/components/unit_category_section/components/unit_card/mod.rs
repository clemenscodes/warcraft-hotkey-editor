pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitCardView;
mod style;

use components::unit_card_button::UnitCardButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitCardModel;
use presentation::{UnitCardPresentation, use_unit_card};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitCard(props: UnitCardView) -> Element {
    let model = UnitCardModel::from(&props);
    let UnitCardPresentation {
        icon_path,
        display_name,
        unit_identity,
        selection_state,
        click_handler,
        key_press_handler,
    } = use_unit_card(&model);
    rsx! {
        div {
            class: CLASS,
            UnitCardButton {
                icon_path,
                display_name,
                unit_identity,
                selection_state,
                click_handler,
                key_press_handler,
            }
        }
    }
}

assert_component!(UnitCard);

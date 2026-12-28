pub mod components;
mod model;
mod view;

pub use view::CardSummaryView;
mod style;

use components::object_code_caption::ObjectCodeCaption;
use components::unit_card_name::UnitCardName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardSummaryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CardSummary(props: CardSummaryView) -> Element {
    let model = CardSummaryModel::from(&props);
    let display_name = model.display_name.clone();
    let unit_identity = model.unit_identity;
    let selection_state = model.selection_state;
    rsx! {
        div {
            class: CLASS,
            UnitCardName {
                text: display_name,
            }
            ObjectCodeCaption {
                unit_identity,
                selection_state,
            }
        }
    }
}

assert_component!(CardSummary);

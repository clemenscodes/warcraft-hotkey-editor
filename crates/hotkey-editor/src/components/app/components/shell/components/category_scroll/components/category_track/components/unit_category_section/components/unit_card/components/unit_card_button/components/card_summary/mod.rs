pub mod components;
mod model;
mod view;

pub use view::CardSummaryView;
mod style;

use components::object_id_caption::ObjectIdCaption;
use components::unit_card_name::UnitCardName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardSummaryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CardSummary(props: CardSummaryModel) -> Element {
    let display_name = props.display_name.clone();
    let unit_id = props.unit_id;
    let selection_state = props.selection_state;
    rsx! {
        div {
            class: CLASS,
            UnitCardName {
                text: display_name,
            }
            ObjectIdCaption {
                unit_id,
                selection_state,
            }
        }
    }
}

assert_component!(CardSummary);

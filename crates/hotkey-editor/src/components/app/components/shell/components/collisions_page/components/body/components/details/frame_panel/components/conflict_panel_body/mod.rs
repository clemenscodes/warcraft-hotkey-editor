mod model;
mod style;
mod view;

pub use view::ConflictPanelBodyView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::card_caption::CardCaption;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_card_model::ConflictCardModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::multiple_stack::MultipleStack;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::pair_row::PairRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictPanelBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictPanelBody(props: ConflictPanelBodyModel) -> Element {
    let models = props.models;
    if let Some(model) = models.into_iter().next() {
        let ConflictCardModel {
            role_label,
            pair,
            multi,
            marker,
        } = model;
        rsx! {
            div {
                class: CLASS,
                CardCaption {
                    text: role_label,
                }
                PairRow {
                    pair,
                }
                MultipleStack {
                    abilities: multi,
                    marker,
                }
            }
        }
    } else {
        rsx! {
            div {
                class: CLASS,
            }
        }
    }
}

assert_component!(ConflictPanelBody);

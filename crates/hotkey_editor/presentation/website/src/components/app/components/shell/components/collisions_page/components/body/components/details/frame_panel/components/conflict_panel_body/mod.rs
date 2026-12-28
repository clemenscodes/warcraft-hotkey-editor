mod model;
mod style;
mod view;

pub use view::ConflictPanelBodyView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::card_caption::CardCaption;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::outline::ConflictCardModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::multiple_stack::MultipleStack;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::pair_row::PairRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictPanelBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictPanelBody(props: ConflictPanelBodyView) -> Element {
    let model = ConflictPanelBodyModel::from(&props);
    let models = model.models;
    let content = models.into_iter().next().map(|model| {
        let ConflictCardModel {
            role_label,
            pair,
            multiple_conflicts,
            marker,
        } = model;
        rsx! {
                CardCaption {
                    text: role_label,
                }
                PairRow {
                    pair,
                }
                MultipleStack {
                    abilities: multiple_conflicts,
                    marker,
                }
        }
    });
    rsx! {
        div {
            class: CLASS,
            {content}
        }
    }
}

assert_component!(ConflictPanelBody);

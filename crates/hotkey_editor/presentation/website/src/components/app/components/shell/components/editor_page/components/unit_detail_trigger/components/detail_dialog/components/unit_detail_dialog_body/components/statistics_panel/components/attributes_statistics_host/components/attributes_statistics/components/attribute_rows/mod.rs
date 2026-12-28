pub mod components;
mod model;
mod view;

pub use view::AttributeRowsView;
mod style;

use components::agility_row::AgilityRow;
use components::intelligence_row::IntelligenceRow;
use components::strength_row::StrengthRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AttributeRowsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AttributeRows(props: AttributeRowsView) -> Element {
    let model = AttributeRowsModel::from(&props);
    let strength = model.strength;
    let strength_priority = model.strength_priority;
    let agility = model.agility;
    let agility_priority = model.agility_priority;
    let intelligence = model.intelligence;
    let intelligence_priority = model.intelligence_priority;
    rsx! {
        div {
            class: CLASS,
            StrengthRow {
                statistic: strength,
                priority_state: strength_priority,
            }
            AgilityRow {
                statistic: agility,
                priority_state: agility_priority,
            }
            IntelligenceRow {
                statistic: intelligence,
                priority_state: intelligence_priority,
            }
        }
    }
}

assert_component!(AttributeRows);

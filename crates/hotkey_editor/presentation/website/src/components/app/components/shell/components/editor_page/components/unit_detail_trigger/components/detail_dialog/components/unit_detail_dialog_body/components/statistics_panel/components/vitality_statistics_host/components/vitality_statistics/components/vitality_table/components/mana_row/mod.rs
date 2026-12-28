mod components;
mod model;
mod view;

pub use view::ManaRowView;
mod style;

use super::super::super::super::super::super::super::statistic_label::StatisticLabel;
use components::mana_value::ManaValue;
use components::regeneration_rate::RegenerationRate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ManaRowModel;
use style::CLASS;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Mana";

#[component]
pub fn ManaRow(props: ManaRowView) -> Element {
    let model = ManaRowModel::from(&props);
    let value = model.value;
    let regeneration = model.regeneration;
    rsx! {
        div {
            class: CLASS,
            StatisticLabel {
                text: LABEL_TEXT,
            }
            ManaValue {
                value,
            }
            RegenerationRate {
                value: regeneration,
            }
        }
    }
}

assert_component!(ManaRow);

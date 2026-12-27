mod components;
mod model;
mod view;

pub use view::ManaRowView;
mod style;

use super::super::super::super::super::super::super::stat_label::StatLabel;
use components::mana_value::ManaValue;
use components::regeneration_rate::RegenerationRate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ManaRowModel;
use style::CLASS;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Mana";

#[component]
pub fn ManaRow(props: ManaRowModel) -> Element {
    let value = props.value;
    let regen = props.regen;
    rsx! {
        div {
            class: CLASS,
            StatLabel {
                text: LABEL_TEXT,
            }
            ManaValue {
                value,
            }
            RegenerationRate {
                value: regen,
            }
        }
    }
}

assert_component!(ManaRow);

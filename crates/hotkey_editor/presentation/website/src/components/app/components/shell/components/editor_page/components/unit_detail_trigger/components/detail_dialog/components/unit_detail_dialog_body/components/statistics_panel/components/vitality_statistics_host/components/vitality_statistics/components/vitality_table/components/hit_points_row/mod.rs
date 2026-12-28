mod components;
mod model;
mod view;

pub use view::HitPointsRowView;
mod style;

use super::super::super::super::super::super::super::statistic_label::StatisticLabel;
use components::hit_points_value::HitPointsValue;
use components::regeneration_gain::RegenerationGain;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HitPointsRowModel;
use style::CLASS;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Hit Points";

#[component]
pub fn HitPointsRow(props: HitPointsRowView) -> Element {
    let model = HitPointsRowModel::from(&props);
    let value = model.value;
    let regeneration = model.regeneration;
    rsx! {
        div {
            class: CLASS,
            StatisticLabel {
                text: LABEL_TEXT,
            }
            HitPointsValue {
                value,
            }
            RegenerationGain {
                value: regeneration,
            }
        }
    }
}

assert_component!(HitPointsRow);

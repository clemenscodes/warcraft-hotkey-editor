mod model;
mod view;

pub use view::EffectiveHitPointsRowView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_label::StatLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_value::StatValue;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EffectiveHitPointsRowModel;
use style::CLASS;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Effective Hit Points";

#[component]
pub fn EffectiveHitPointsRow(props: EffectiveHitPointsRowModel) -> Element {
    let value = props.value;
    rsx! {
        div {
            class: CLASS,
            StatLabel {
                text: LABEL_TEXT,
            }
            StatValue {
                value,
            }
        }
    }
}

assert_component!(EffectiveHitPointsRow);

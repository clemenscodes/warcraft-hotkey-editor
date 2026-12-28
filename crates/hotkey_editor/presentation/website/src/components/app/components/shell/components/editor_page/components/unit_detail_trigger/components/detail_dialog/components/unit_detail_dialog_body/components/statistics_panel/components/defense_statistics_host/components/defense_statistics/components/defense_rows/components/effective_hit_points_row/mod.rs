mod model;
mod view;

pub use view::EffectiveHitPointsRowView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::statistic_label::StatisticLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::value_figure::ValueFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EffectiveHitPointsRowModel;
use style::CLASS;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Effective Hit Points";

#[component]
pub fn EffectiveHitPointsRow(props: EffectiveHitPointsRowView) -> Element {
    let model = EffectiveHitPointsRowModel::from(&props);
    let value = model.value;
    rsx! {
        div {
            class: CLASS,
            StatisticLabel {
                text: LABEL_TEXT,
            }
            ValueFigure {
                value,
            }
        }
    }
}

assert_component!(EffectiveHitPointsRow);

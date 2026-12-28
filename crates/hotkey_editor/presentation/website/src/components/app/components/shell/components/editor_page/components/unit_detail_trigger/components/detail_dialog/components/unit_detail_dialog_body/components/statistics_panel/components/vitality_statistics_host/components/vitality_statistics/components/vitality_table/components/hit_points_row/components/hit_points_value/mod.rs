mod model;
mod view;

mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::StatisticFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HitPointsValueModel;
use view::HitPointsValueView;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HitPointsValue(props: HitPointsValueView) -> Element {
    let model = HitPointsValueModel::from(&props);
    let value = model.value;
    let text = value.compose_figure_text();
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(HitPointsValue);

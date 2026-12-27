mod model;
mod view;

mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_figure::StatFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HitPointsValueModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HitPointsValue(props: HitPointsValueModel) -> Element {
    let value = props.value;
    let text = value.display();
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(HitPointsValue);

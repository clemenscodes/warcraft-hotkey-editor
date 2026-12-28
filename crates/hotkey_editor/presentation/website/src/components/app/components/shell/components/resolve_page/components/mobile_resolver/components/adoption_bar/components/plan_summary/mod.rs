pub mod components;
mod model;
mod view;

pub use view::PlanSummaryView;
mod style;
use components::count_line::CountLine;
use components::plan_title::PlanTitle;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlanSummaryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlanSummary(props: PlanSummaryView) -> Element {
    let model = PlanSummaryModel::from(&props);
    let moves_text = model.moves_text;
    let unresolved_count = model.unresolved_count;
    rsx! {
        div {
            class: CLASS,
            PlanTitle {}
            CountLine {
                moves_text,
                unresolved_count,
            }
        }
    }
}

assert_component!(PlanSummary);

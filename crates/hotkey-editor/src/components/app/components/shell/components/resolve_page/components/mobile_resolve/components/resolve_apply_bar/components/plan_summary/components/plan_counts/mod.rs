pub mod components;
mod model;
mod view;

pub use view::PlanCountsView;
mod style;
use components::plan_unresolved::PlanUnresolved;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlanCountsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlanCounts(props: PlanCountsModel) -> Element {
    let moves_text = props.moves_text;
    let unresolved_count = props.unresolved_count;
    rsx! {
        span {
            class: CLASS,
            "{moves_text}"
            if unresolved_count > 0 {
                " · "
                PlanUnresolved {
                    count: unresolved_count,
                }
            }
        }
    }
}

assert_component!(PlanCounts);

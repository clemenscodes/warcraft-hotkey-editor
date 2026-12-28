pub mod components;
mod model;
mod view;

pub use view::CountLineView;
mod style;
use components::plan_obstacles::PlanObstacles;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CountLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CountLine(props: CountLineView) -> Element {
    let model = CountLineModel::from(&props);
    let moves_text = model.moves_text;
    let unresolved_count = model.unresolved_count;
    rsx! {
        span {
            class: CLASS,
            "{moves_text}"
            if unresolved_count > 0 {
                " · "
                PlanObstacles {
                    count: unresolved_count,
                }
            }
        }
    }
}

assert_component!(CountLine);

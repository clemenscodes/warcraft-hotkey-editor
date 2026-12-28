mod model;
mod view;

pub use view::PlanUnresolvedView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlanUnresolvedModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn PlanObstacles(props: PlanUnresolvedView) -> Element {
    let model = PlanUnresolvedModel::from(&props);
    let count = model.count;
    rsx! {
        span {
            class: CLASS,
            "{count} unresolved"
        }
    }
}

assert_component!(PlanObstacles);

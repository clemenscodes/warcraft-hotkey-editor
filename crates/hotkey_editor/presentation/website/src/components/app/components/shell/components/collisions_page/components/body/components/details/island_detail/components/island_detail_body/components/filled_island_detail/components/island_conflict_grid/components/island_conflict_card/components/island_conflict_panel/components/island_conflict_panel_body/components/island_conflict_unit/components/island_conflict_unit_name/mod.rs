mod model;
mod view;

pub use view::IslandConflictUnitNameView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictUnitNameModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn IslandConflictUnitName(props: IslandConflictUnitNameView) -> Element {
    let model = IslandConflictUnitNameModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(IslandConflictUnitName);

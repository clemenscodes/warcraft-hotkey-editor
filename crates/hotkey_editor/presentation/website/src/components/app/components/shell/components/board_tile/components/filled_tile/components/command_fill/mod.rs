mod model;
mod view;

pub use view::CommandFillView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CommandFillModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CommandFill(props: CommandFillView) -> Element {
    let model = CommandFillModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(CommandFill);

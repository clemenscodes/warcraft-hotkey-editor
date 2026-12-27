mod model;
mod view;

pub use view::ObjectIdLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ObjectIdLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ObjectIdLabel(props: ObjectIdLabelModel) -> Element {
    rsx! {
        code {
            class: CLASS,
            {props.unit_id.value()}
        }
    }
}

assert_component!(ObjectIdLabel);

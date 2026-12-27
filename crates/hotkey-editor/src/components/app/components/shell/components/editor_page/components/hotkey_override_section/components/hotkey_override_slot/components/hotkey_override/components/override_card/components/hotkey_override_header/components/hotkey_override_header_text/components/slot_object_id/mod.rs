mod model;
mod view;

pub use view::SlotObjectIdView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::SlotObjectIdModel;

#[component]
pub fn SlotObjectId(props: SlotObjectIdModel) -> Element {
    rsx! {
        code {
            class: CLASS,
            {props.object_id.value()}
        }
    }
}

assert_component!(SlotObjectId);

mod model;
mod view;

pub use view::SourceObjectIdView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SourceObjectIdModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn SourceObjectId(props: SourceObjectIdModel) -> Element {
    let unit_id = props.unit_id;
    rsx! {
        code {
            class: CLASS,
            {unit_id.value()}
        }
    }
}

assert_component!(SourceObjectId);

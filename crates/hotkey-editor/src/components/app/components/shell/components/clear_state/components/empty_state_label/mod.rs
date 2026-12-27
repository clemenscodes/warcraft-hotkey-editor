mod model;
mod view;

pub use view::EmptyStateLabelView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EmptyStateLabelModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn EmptyStateLabel(props: EmptyStateLabelModel) -> Element {
    let text = props.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(EmptyStateLabel);

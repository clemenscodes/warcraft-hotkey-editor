mod model;
mod view;

pub use view::EmptyStateLabelView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EmptyStateLabelModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn EmptyStateLabel(props: EmptyStateLabelView) -> Element {
    let model = EmptyStateLabelModel::from(&props);
    let text = model.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(EmptyStateLabel);

mod model;
mod view;

pub use view::SummaryTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SummaryTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SummaryText(props: SummaryTextModel) -> Element {
    let description = props.description.clone();
    rsx! {
        p {
            class: CLASS,
            {description}
        }
    }
}

assert_component!(SummaryText);

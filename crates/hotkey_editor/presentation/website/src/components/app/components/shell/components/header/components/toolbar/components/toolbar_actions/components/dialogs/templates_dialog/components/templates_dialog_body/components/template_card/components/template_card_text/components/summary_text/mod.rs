mod model;
mod view;

pub use view::SummaryTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SummaryTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SummaryText(props: SummaryTextView) -> Element {
    let model = SummaryTextModel::from(&props);
    let description = model.description.clone();
    rsx! {
        p {
            class: CLASS,
            {description}
        }
    }
}

assert_component!(SummaryText);

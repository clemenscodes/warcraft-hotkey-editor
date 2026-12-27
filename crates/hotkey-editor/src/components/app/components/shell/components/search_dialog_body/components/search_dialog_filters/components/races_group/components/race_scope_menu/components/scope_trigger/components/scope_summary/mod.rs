mod model;
mod view;

pub use view::ScopeSummaryView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ScopeSummaryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ScopeSummary(props: ScopeSummaryModel) -> Element {
    let summary = props.summary;
    rsx! {
        span {
            class: CLASS,
            {summary}
        }
    }
}

assert_component!(ScopeSummary);

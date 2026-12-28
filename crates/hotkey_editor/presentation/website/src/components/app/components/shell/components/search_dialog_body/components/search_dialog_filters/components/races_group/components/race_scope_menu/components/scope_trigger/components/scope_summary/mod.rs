mod model;
mod view;

pub use view::ScopeSummaryView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ScopeSummaryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ScopeSummary(props: ScopeSummaryView) -> Element {
    let model = ScopeSummaryModel::from(&props);
    let summary = model.summary;
    rsx! {
        span {
            class: CLASS,
            {summary}
        }
    }
}

assert_component!(ScopeSummary);

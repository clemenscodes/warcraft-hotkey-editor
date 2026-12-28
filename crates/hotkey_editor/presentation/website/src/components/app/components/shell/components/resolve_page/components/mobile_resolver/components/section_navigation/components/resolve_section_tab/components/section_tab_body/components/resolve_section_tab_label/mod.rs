mod model;
mod view;

pub use view::ResolveSectionTabLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolveSectionTabLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolveSectionTabLabel(props: ResolveSectionTabLabelView) -> Element {
    let model = ResolveSectionTabLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ResolveSectionTabLabel);

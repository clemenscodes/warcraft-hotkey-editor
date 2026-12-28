mod model;
mod view;

pub use view::RaceTabLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceTabLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTabLabel(props: RaceTabLabelView) -> Element {
    let model = RaceTabLabelModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(RaceTabLabel);

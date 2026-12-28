mod model;
mod view;

pub use view::StateLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::StateLabelModel;

#[component]
pub fn StateLabel(props: StateLabelView) -> Element {
    let model = StateLabelModel::from(&props);
    let content = model.text.map(|text| {
        rsx! {
            p {
                class: CLASS,
                {text}
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(StateLabel);

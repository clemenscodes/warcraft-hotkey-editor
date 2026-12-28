mod model;
mod view;

pub use view::EmptyOverrideView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::EmptyOverrideModel;

#[component]
pub fn EmptyOverride(props: EmptyOverrideView) -> Element {
    let model = EmptyOverrideModel::from(&props);
    let message = model.message;
    rsx! {
        div {
            class: CLASS,
            p {


                {message}
            }
        }
    }
}

assert_component!(EmptyOverride);

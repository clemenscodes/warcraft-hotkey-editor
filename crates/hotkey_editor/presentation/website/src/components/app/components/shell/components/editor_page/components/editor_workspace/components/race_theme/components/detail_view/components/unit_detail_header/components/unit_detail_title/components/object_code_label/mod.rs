mod model;
mod view;

pub use view::ObjectIdentityLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ObjectIdentityLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ObjectCodeLabel(props: ObjectIdentityLabelView) -> Element {
    let model = ObjectIdentityLabelModel::from(&props);
    rsx! {
        code {
            class: CLASS,
            {model.unit_identity.text()}
        }
    }
}

assert_component!(ObjectCodeLabel);

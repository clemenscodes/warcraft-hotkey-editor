mod model;
mod view;

pub use view::SlotObjectIdentityView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::SlotObjectIdentityModel;

#[component]
pub fn SlotObjectCode(props: SlotObjectIdentityView) -> Element {
    let model = SlotObjectIdentityModel::from(&props);
    rsx! {
        code {
            class: CLASS,
            {model.object_identity.text()}
        }
    }
}

assert_component!(SlotObjectCode);

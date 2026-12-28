mod model;
mod view;

pub use view::ConflictObjectIdentityView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictObjectIdentityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictObjectCode(props: ConflictObjectIdentityView) -> Element {
    let model = ConflictObjectIdentityModel::from(&props);
    let object_identity = model.object_identity;
    rsx! {
        code {
            class: CLASS,
            {object_identity.text()}
        }
    }
}

assert_component!(ConflictObjectCode);

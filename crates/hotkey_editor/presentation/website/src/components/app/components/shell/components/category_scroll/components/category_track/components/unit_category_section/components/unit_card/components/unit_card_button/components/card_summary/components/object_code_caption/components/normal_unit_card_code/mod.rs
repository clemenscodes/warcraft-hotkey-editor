mod model;
mod view;

pub use view::NormalUnitCardIdentityView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NormalUnitCardIdentityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NormalUnitCardCode(props: NormalUnitCardIdentityView) -> Element {
    let model = NormalUnitCardIdentityModel::from(&props);
    rsx! {
        code {
            class: CLASS,
            {model.unit_identity.text()}
        }
    }
}

assert_component!(NormalUnitCardCode);

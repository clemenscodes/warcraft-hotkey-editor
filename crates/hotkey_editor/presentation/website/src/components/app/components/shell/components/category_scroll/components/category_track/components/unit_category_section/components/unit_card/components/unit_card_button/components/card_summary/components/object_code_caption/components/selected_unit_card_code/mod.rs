mod model;
mod view;

pub use view::SelectedUnitCardIdentityView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SelectedUnitCardIdentityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SelectedUnitCardCode(props: SelectedUnitCardIdentityView) -> Element {
    let model = SelectedUnitCardIdentityModel::from(&props);
    rsx! {
        code {
            class: CLASS,
            {model.unit_identity.text()}
        }
    }
}

assert_component!(SelectedUnitCardCode);

mod model;
mod view;

pub use view::PagerCardIdentityView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardIdentityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCardCode(props: PagerCardIdentityView) -> Element {
    let model = PagerCardIdentityModel::from(&props);
    rsx! {
        code {
            class: CLASS,
            {model.unit_identity.text()}
        }
    }
}

assert_component!(PagerCardCode);

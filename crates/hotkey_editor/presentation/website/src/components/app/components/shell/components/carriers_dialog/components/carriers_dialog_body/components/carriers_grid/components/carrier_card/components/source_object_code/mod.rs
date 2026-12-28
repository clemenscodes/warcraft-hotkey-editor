mod model;
mod view;

pub use view::SourceObjectIdentityView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SourceObjectIdentityModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn SourceObjectCode(props: SourceObjectIdentityView) -> Element {
    let model = SourceObjectIdentityModel::from(&props);
    let unit_identity = model.unit_identity;
    rsx! {
        code {
            class: CLASS,
            {unit_identity.text()}
        }
    }
}

assert_component!(SourceObjectCode);

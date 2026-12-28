mod model;
mod view;

pub use view::ObjectIdentityView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ObjectIdentityModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn ObjectCode(props: ObjectIdentityView) -> Element {
    let model = ObjectIdentityModel::from(&props);
    let text = model.text;
    rsx! {
        code {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ObjectCode);

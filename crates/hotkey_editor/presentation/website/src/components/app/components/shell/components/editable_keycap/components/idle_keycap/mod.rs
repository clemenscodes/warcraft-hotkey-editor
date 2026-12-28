mod model;
mod view;

pub use view::IdleKeycapView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

use model::IdleKeycapModel;

#[component]
pub fn IdleKeycap(props: IdleKeycapView) -> Element {
    let model = IdleKeycapModel::from(&props);
    let label = model.label;
    rsx! {
        div {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(IdleKeycap);

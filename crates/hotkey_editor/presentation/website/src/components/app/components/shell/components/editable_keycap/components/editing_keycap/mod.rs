mod model;
mod view;

pub use view::EditingKeycapView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

use model::EditingKeycapModel;

#[component]
pub fn EditingKeycap(props: EditingKeycapView) -> Element {
    let model = EditingKeycapModel::from(&props);
    let label = model.label;
    rsx! {
        div {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(EditingKeycap);

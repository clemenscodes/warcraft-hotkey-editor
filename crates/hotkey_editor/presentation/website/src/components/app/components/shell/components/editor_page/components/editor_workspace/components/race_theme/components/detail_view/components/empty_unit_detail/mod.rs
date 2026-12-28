mod model;
mod view;

pub use view::EmptyUnitDetailView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::EmptyUnitDetailModel;

#[component]
pub fn EmptyUnitDetail(props: EmptyUnitDetailView) -> Element {
    let model = EmptyUnitDetailModel::from(&props);
    let message = model.message;
    rsx! {
        section {
            class: CLASS,
            {message}
        }
    }
}

assert_component!(EmptyUnitDetail);

mod model;
mod view;

pub use view::EmptyUnitDetailView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::EmptyUnitDetailModel;

#[component]
pub fn EmptyUnitDetail(props: EmptyUnitDetailModel) -> Element {
    let message = props.message;
    rsx! {
        section {
            class: CLASS,
            {message}
        }
    }
}

assert_component!(EmptyUnitDetail);

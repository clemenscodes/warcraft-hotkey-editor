mod model;
mod view;

pub use view::ScopeBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ScopeBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ScopeBackdrop(props: ScopeBackdropModel) -> Element {
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            onclick,
        }
    }
}

assert_component!(ScopeBackdrop);

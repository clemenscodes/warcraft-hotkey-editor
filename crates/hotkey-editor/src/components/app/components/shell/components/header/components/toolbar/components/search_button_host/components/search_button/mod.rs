mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::SearchButtonView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_button_surface::ToolbarButtonSurface;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SearchButtonModel;
use presentation::SearchButtonPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchButton(props: SearchButtonModel) -> Element {
    let SearchButtonPresentation {
        icon,
        aria_label,
        aria_haspopup,
        expansion_state,
        onclick,
    } = SearchButtonPresentation::from(&props);
    rsx! {
        div {
            class: CLASS,
            ToolbarButtonSurface {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                onclick,
            }
        }
    }
}

assert_component!(SearchButton);

mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::SearchButtonView;

use crate::components::app::components::shell::components::header::components::toolbar::components::surface_button::SurfaceButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SearchButtonModel;
use presentation::SearchButtonPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchButton(props: SearchButtonView) -> Element {
    let model = SearchButtonModel::from(&props);
    let SearchButtonPresentation {
        icon,
        accessible_label,
        popup_kind,
        expansion_state,
        click_handler,
    } = SearchButtonPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            SurfaceButton {
                icon,
                accessible_label,
                popup_kind,
                expansion_state,
                click_handler,
            }
        }
    }
}

assert_component!(SearchButton);

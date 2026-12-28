pub mod components;
mod model;
mod style;
mod view;

pub use view::ClearStateView;

use components::clear_icon::ClearIcon;
use components::empty_state_label::EmptyStateLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ClearStateModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ClearState(props: ClearStateView) -> Element {
    let model = ClearStateModel::from(&props);
    let text = model.text;
    rsx! {
        section {
            class: CLASS,
            ClearIcon {}
            EmptyStateLabel {
                text,
            }
        }
    }
}

assert_component!(ClearState);

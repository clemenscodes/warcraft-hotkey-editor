pub mod components;
mod model;
mod view;

pub use view::MoveCardView;
mod style;

use components::move_panel::MovePanel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MoveCardModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MoveCard(props: MoveCardView) -> Element {
    let model = MoveCardModel::from(&props);
    let move_view = model.move_view;
    rsx! {
        div {
            class: CLASS,
            MovePanel {
                move_view,
            }
        }
    }
}

assert_component!(MoveCard);

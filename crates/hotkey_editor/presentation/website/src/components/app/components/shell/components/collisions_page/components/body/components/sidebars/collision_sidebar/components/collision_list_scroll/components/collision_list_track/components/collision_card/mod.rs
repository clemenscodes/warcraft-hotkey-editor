pub mod components;
mod model;
mod view;

pub use view::CollisionCardView;
pub mod state;
mod style;

use components::collision_card_button::CollisionCardButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionCardModel;
pub use state::{CollisionCardContent, CollisionCardData};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionCard(props: CollisionCardView) -> Element {
    let model = CollisionCardModel::from(&props);
    let selection_state = model.selection_state;
    let click_handler = model.click_handler;
    let count = model.count;
    let content = model.content;
    rsx! {
        div {
            class: CLASS,
            CollisionCardButton {
                selection_state,
                click_handler,
                count,
                content,
            }
        }
    }
}

assert_component!(CollisionCard);

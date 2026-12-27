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
pub fn CollisionCard(props: CollisionCardModel) -> Element {
    let selection_state = props.selection_state;
    let onclick = props.onclick;
    let count = props.count;
    let content = props.content;
    rsx! {
        div {
            class: CLASS,
            CollisionCardButton {
                selection_state,
                onclick,
                count,
                content,
            }
        }
    }
}

assert_component!(CollisionCard);

pub mod components;
mod model;
mod view;

pub use view::CollisionCardButtonView;

use components::idle_collision_card_button::IdleCollisionCardButton;
use components::selected_collision_card_button::SelectedCollisionCardButton;
use dioxus::prelude::{Element, component, rsx};
use model::CollisionCardButtonModel;
use tw_macro::assert_component;

#[component]
pub fn CollisionCardButton(props: CollisionCardButtonView) -> Element {
    let model = CollisionCardButtonModel::from(&props);
    match model.selection_state {
        true => {
            let click_handler = model.click_handler;
            let count = model.count;
            let content = model.content;
            rsx! {
                SelectedCollisionCardButton {
                    click_handler,
                    count,
                    content,
                }
            }
        }
        false => {
            let click_handler = model.click_handler;
            let count = model.count;
            let content = model.content;
            rsx! {
                IdleCollisionCardButton {
                    click_handler,
                    count,
                    content,
                }
            }
        }
    }
}

assert_component!(CollisionCardButton);

mod model;
mod view;

pub use view::CollisionCardMetaView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::collision_card_primary::CollisionCardPrimary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionCardMetaModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionCardMeta(props: CollisionCardMetaModel) -> Element {
    let count = props.count;
    let content = props.content;
    rsx! {
        div {
            class: CLASS,
            CollisionCardPrimary {
                content,
            }
            CollisionCount {
                count,
            }
        }
    }
}

assert_component!(CollisionCardMeta);

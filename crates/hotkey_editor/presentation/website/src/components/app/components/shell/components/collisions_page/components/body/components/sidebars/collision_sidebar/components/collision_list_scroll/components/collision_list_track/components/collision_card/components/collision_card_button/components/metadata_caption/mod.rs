mod model;
mod view;

pub use view::MetadataCaptionView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::collision_card_primary::CollisionCardPrimary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MetadataCaptionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MetadataCaption(props: MetadataCaptionView) -> Element {
    let model = MetadataCaptionModel::from(&props);
    let count = model.count;
    let content = model.content;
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

assert_component!(MetadataCaption);

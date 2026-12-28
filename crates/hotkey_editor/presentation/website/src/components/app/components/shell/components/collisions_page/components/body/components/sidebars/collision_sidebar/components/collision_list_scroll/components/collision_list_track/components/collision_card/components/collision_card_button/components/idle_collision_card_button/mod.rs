mod model;
mod view;

pub use view::IdleCollisionCardButtonView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::metadata_caption::MetadataCaption;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::leading_icon::LeadingIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IdleCollisionCardButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IdleCollisionCardButton(props: IdleCollisionCardButtonView) -> Element {
    let model = IdleCollisionCardButtonModel::from(&props);
    let click_handler = model.click_handler;
    let count = model.count;
    let content = model.content;
    let visual_content = content.clone();
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            LeadingIcon {
                content: visual_content,
            }
            MetadataCaption {
                content,
                count,
            }
        }
    }
}

assert_component!(IdleCollisionCardButton);

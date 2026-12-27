mod model;
mod view;

pub use view::SelectedCollisionCardButtonView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::metadata_caption::MetadataCaption;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::components::collision_card_button::components::leading_icon::LeadingIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SelectedCollisionCardButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SelectedCollisionCardButton(props: SelectedCollisionCardButtonModel) -> Element {
    let onclick = props.onclick;
    let count = props.count;
    let content = props.content;
    let visual_content = content.clone();
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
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

assert_component!(SelectedCollisionCardButton);

pub mod components;
mod model;
mod view;

pub use view::CollisionListScrollView;
mod style;

use crate::components::app::components::shell::components::drag_scroll::{
    DragScrollBindings, use_drag_scroll,
};
use components::collision_list_track::CollisionListTrack;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionListScrollModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionListScroll(props: CollisionListScrollView) -> Element {
    let model = CollisionListScrollModel::from(&props);
    let cards = model.cards;
    let DragScrollBindings {
        mount_handler,
        pointer_down_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
        capture_loss_handler,
    } = use_drag_scroll();
    rsx! {
        div {
            class: CLASS,
            onmounted: mount_handler,
            onpointerdown: pointer_down_handler,
            onpointermove: pointer_move_handler,
            onpointerup: pointer_up_handler,
            onpointercancel: pointer_cancellation_handler,
            onlostpointercapture: capture_loss_handler,
            CollisionListTrack {
                cards,
            }
        }
    }
}

assert_component!(CollisionListScroll);

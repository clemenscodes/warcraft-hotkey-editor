pub mod components;
mod model;
mod view;

pub use view::CategoryScrollView;
mod style;

use crate::components::app::components::shell::components::drag_scroll::{
    DragScrollBindings, use_drag_scroll,
};
use components::category_track::CategoryTrack;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use hotkey_editor_application::unit::UnitKind;
use model::CategoryScrollModel;
use style::CLASS;
use tw_macro::assert_component;

pub fn unit_kind_key(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Hero => "hero",
        UnitKind::Soldier => "soldier",
        UnitKind::Worker => "worker",
        UnitKind::Structure => "building",
    }
}

#[component]
pub fn CategoryScroll(props: CategoryScrollView) -> Element {
    let model = CategoryScrollModel::from(&props);
    let groups = model.groups;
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
            CategoryTrack {
                groups,
            }
        }
    }
}

assert_component!(CategoryScroll);

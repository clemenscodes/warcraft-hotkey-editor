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
use model::CategoryScrollModel;
use style::CLASS;
use tw_macro::assert_component;
use warcraft_core_unit::UnitKind;

pub fn unit_kind_key(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Hero => "hero",
        UnitKind::Soldier => "soldier",
        UnitKind::Worker => "worker",
        UnitKind::Structure => "building",
    }
}

#[component]
pub fn CategoryScroll(props: CategoryScrollModel) -> Element {
    let groups = props.groups;
    let DragScrollBindings {
        on_mount,
        onpointerdown,
        onpointermove,
        onpointerup,
        onpointercancel,
        onlostpointercapture,
    } = use_drag_scroll();
    rsx! {
        div {
            class: CLASS,
            onmounted: on_mount,
            onpointerdown,
            onpointermove,
            onpointerup,
            onpointercancel,
            onlostpointercapture,
            CategoryTrack {
                groups,
            }
        }
    }
}

assert_component!(CategoryScroll);

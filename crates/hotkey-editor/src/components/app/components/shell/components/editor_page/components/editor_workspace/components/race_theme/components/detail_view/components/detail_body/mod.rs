pub mod components;
mod model;
mod view;

pub use view::DetailBodyView;
mod style;

use components::unit_detail_row::UnitDetailRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DetailBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DetailBody(props: DetailBodyModel) -> Element {
    let grid_slots = props.grid_slots;
    let override_target = props.override_target;
    rsx! {
        div {
            class: CLASS,
            UnitDetailRow {
                grid_slots,
                override_target,
            }
        }
    }
}

assert_component!(DetailBody);

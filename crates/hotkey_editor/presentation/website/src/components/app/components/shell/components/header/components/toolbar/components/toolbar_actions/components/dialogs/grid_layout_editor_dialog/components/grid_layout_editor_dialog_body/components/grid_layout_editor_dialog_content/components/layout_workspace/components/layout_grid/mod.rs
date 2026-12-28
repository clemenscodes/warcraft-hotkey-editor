pub mod components;
mod model;
mod view;

pub use view::LayoutGridView;
mod style;

use components::layout_tile::LayoutTile;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LayoutGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutGrid(props: LayoutGridView) -> Element {
    let model = LayoutGridModel::from(&props);
    let cells = model.cells;
    rsx! {
        div {
            class: CLASS,
            for cell in cells {
                LayoutTile {
                    state: cell.state,
                    label: cell.label,
                    coordinate: cell.coordinate,
                    drag_start_handler: cell.drag_start_handler,
                    drag_end_handler: cell.drag_end_handler,
                    drag_movement_handler: cell.drag_movement_handler,
                    drop_handler: cell.drop_handler,
                    click_handler: cell.click_handler,
                }
            }
        }
    }
}

assert_component!(LayoutGrid);

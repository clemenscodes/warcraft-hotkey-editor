pub mod components;
mod model;
mod view;

pub use view::CarriersDialogBodyView;
mod style;

use components::carriers_grid::CarriersGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CarriersDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CarriersDialogBody(props: CarriersDialogBodyView) -> Element {
    let model = CarriersDialogBodyModel::from(&props);
    let carriers = model.carriers;
    rsx! {
        div {
            class: CLASS,
            CarriersGrid {
                carriers,
            }
        }
    }
}

assert_component!(CarriersDialogBody);

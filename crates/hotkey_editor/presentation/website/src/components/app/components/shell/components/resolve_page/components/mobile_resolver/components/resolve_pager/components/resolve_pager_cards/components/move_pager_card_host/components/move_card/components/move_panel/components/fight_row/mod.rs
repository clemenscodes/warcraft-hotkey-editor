pub mod components;
mod model;
mod view;

pub use view::FightRowView;
mod style;

use components::anchor_column::AnchorColumn;
use components::fight_column::FightColumn;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightRow(props: FightRowView) -> Element {
    let model = FightRowModel::from(&props);
    let move_view = model.move_view;
    let mover_view = move_view.clone();
    rsx! {
        div {
            class: CLASS,
            FightColumn {
                move_view: mover_view,
            }
            AnchorColumn {
                move_view,
            }
        }
    }
}

assert_component!(FightRow);

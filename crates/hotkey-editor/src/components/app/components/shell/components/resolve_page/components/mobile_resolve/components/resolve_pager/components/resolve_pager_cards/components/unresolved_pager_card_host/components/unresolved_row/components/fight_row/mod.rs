pub mod components;
mod model;
mod view;

pub use view::FightRowView;
mod style;

use components::fight_column::FightColumn;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightRow(props: FightRowModel) -> Element {
    let unresolved_view = props.unresolved_view;
    rsx! {
        div {
            class: CLASS,
            FightColumn {
                unresolved_view,
            }
        }
    }
}

assert_component!(FightRow);

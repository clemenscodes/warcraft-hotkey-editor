pub mod components;
mod model;
mod view;

pub use view::UnresolvedPagerCardHostView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::unresolved_pager_card_host::components::unresolved_row::UnresolvedRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnresolvedPagerCardHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnresolvedPagerCardHost(props: UnresolvedPagerCardHostView) -> Element {
    let model = UnresolvedPagerCardHostModel::from(&props);
    let unresolved_view = model.unresolved_view;
    rsx! {
        div {
            class: CLASS,
            UnresolvedRow {
                unresolved_view,
            }
        }
    }
}

assert_component!(UnresolvedPagerCardHost);

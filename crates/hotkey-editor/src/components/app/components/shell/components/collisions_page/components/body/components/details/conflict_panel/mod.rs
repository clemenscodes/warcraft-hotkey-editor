pub mod components;
mod model;
mod view;

pub use view::ConflictPanelView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::panel_card::PanelCard;
use components::conflict_panel_body::ConflictPanelBodyView;
use dioxus::prelude::{Element, component, rsx};
use model::ConflictPanelModel;
use tw_macro::assert_component;

#[component]
pub fn ConflictPanel(props: ConflictPanelModel) -> Element {
    let model = props.model;
    let models = vec![model];
    let body = ConflictPanelBodyView { models };
    rsx! {
        PanelCard::<ConflictPanelBodyView> {
            body,
        }
    }
}

assert_component!(ConflictPanel);

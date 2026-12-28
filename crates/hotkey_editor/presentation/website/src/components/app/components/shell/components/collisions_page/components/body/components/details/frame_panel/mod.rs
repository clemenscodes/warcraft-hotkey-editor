pub mod components;
mod model;
mod view;

pub use view::FramePanelView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::panel_card::PanelCard;
use components::conflict_panel_body::ConflictPanelBodyView;
use dioxus::prelude::{Element, component, rsx};
use model::FramePanelModel;
use tw_macro::assert_component;

#[component]
pub fn FramePanel(props: FramePanelView) -> Element {
    let model = FramePanelModel::from(&props);
    let model = model.model;
    let models = vec![model];
    let body = ConflictPanelBodyView { models };
    rsx! {
        PanelCard::<ConflictPanelBodyView> {
            body,
        }
    }
}

assert_component!(FramePanel);

pub mod components;
mod data;
mod model;
mod view;

pub use view::PreviewDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::preview_textarea_host::PreviewTextareaHostView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::PreviewDialogModel;
use tw_macro::assert_component;

#[component]
pub fn PreviewDialog(props: PreviewDialogView) -> Element {
    let model = PreviewDialogModel::from(&props);
    let open_state = model.open_state;
    let open_change_handler = model.open_change_handler;
    let body = PreviewTextareaHostView;
    rsx! {
        WarcraftDialog::<PreviewTextareaHostView,EmptyRegion> {
            title: data::TITLE,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(PreviewDialog);

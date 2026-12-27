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
pub fn PreviewDialog(props: PreviewDialogModel) -> Element {
    let open = props.open;
    let on_open_change = props.on_open_change;
    let body = PreviewTextareaHostView;
    rsx! {
        WarcraftDialog::<PreviewTextareaHostView,EmptyRegion> {
            title: data::TITLE,
            body,
            open,
            on_open_change,
        }
    }
}

assert_component!(PreviewDialog);

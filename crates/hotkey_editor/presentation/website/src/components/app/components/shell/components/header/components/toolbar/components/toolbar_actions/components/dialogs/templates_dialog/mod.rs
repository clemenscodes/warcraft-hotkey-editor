pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::TemplatesDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::templates_dialog_body::TemplatesDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::TemplatesDialogModel;
use presentation::{TemplatesDialogPresentation, use_templates_dialog};
use tw_macro::assert_component;

#[component]
pub fn TemplatesDialog(props: TemplatesDialogView) -> Element {
    let model = TemplatesDialogModel::from(&props);
    let TemplatesDialogPresentation {
        open_state,
        open_change_handler,
        cards,
    } = use_templates_dialog(&model);
    let body = TemplatesDialogBodyView { cards };
    rsx! {
        WarcraftDialog::<TemplatesDialogBodyView,EmptyRegion> {
            title: data::TITLE,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(TemplatesDialog);

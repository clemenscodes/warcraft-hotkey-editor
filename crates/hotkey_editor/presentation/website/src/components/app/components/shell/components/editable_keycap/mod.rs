pub mod components;
mod model;
mod view;

pub use view::EditableKeycapView;
mod state;

use components::editing_keycap::EditingKeycap;
use components::idle_keycap::IdleKeycap;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;

use model::EditableKeycapModel;
pub use state::EditableKeycapState;

#[component]
pub fn EditableKeycap(props: EditableKeycapView) -> Element {
    let model = EditableKeycapModel::from(&props);
    match model.state {
        EditableKeycapState::EditState => {
            let label = model.label.clone();
            rsx! {
                EditingKeycap {
                    label,
                }
            }
        }
        EditableKeycapState::Idleness => {
            let label = model.label.clone();
            rsx! {
                IdleKeycap {
                    label,
                }
            }
        }
    }
}

assert_component!(EditableKeycap);

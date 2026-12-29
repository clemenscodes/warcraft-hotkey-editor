use super::GridLayoutEditorDialogBody;
use super::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, EventHandler, FormEvent, rsx, Props};
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq, Default)]
pub struct GridLayoutEditorDialogBodyView {
    pub cells: Vec<LayoutTileView>,
    pub toggle_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl Layer for GridLayoutEditorDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for GridLayoutEditorDialogBodyView {}

impl Region for GridLayoutEditorDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let cells = self.cells.clone();
        let toggle_state = self.toggle_state;
        let toggle_handler = self.toggle_handler;
        rsx! {
            GridLayoutEditorDialogBody {
                cells,
                toggle_state,
                toggle_handler,
            }
        }
    }
}

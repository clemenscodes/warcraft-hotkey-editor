use super::GridLayoutEditorDialogBody;
use super::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use browser_application::frame::Region;
use dioxus::prelude::*;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq, Default)]
pub struct GridLayoutEditorDialogBodyView {
    pub cells: Vec<LayoutTileView>,
    pub toggle_checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl Layer for GridLayoutEditorDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for GridLayoutEditorDialogBodyView {}

impl Region for GridLayoutEditorDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let cells = self.cells.clone();
        let toggle_checked = self.toggle_checked;
        let on_toggle = self.on_toggle;
        rsx! {
            GridLayoutEditorDialogBody {
                cells,
                toggle_checked,
                on_toggle,
            }
        }
    }
}
